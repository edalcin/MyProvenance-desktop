//! "Procurar atualizações" (#25): consulta o GitHub Releases só quando o usuário pede, baixa o `.msi`, confere o
//! SHA-256 informado pelo GitHub e instala depois que o app fecha. Sem assinatura própria (decisão #25).
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{Arc, Mutex, MutexGuard, OnceLock},
    time::Duration,
};

const ATUAL: &str = env!("CARGO_PKG_VERSION");
const API: &str = "https://api.github.com/repos/edalcin/MyProvenance-desktop/releases/latest";
/// O `.msi` só é aceito deste endereço.
const DOWNLOADS: &str = "https://github.com/edalcin/MyProvenance-desktop/releases/download/";
/// Teto contra um Release errado; o `.msi` tem cerca de 5 MiB.
const TAMANHO_MAXIMO: u64 = 200 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Versao {
    pub numero: String,
    pub novidades: String,
    url: String,
    sha256: String,
    tamanho: u64,
}

#[derive(Default)]
pub enum Estado {
    #[default]
    Parado,
    Procurando,
    EmDia,
    Nova(Versao),
    /// Fração baixada, de 0 a 1.
    Baixando(Versao, f32),
    /// Baixado e conferido; falta fechar o app.
    Pronta(PathBuf),
    /// Pronta, e o pedido de fechar já foi feito: cancelar a pergunta de pendência não o repete.
    Oferecida(PathBuf),
    Erro(String),
}

/// Estado compartilhado com a thread de rede.
#[derive(Clone, Default)]
pub struct Atualizador(Arc<Mutex<Estado>>);

impl Atualizador {
    pub fn estado(&self) -> MutexGuard<'_, Estado> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// `avisar` pede para a UI redesenhar.
    pub fn procurar(&self, avisar: impl Fn() + Send + 'static) {
        *self.estado() = Estado::Procurando;
        let este = self.clone();
        std::thread::spawn(move || {
            *este.estado() = match consultar() {
                Ok(Some(v)) => Estado::Nova(v),
                Ok(None) => Estado::EmDia,
                Err(e) => Estado::Erro(format!("Não foi possível procurar atualizações: {e}")),
            };
            avisar();
        });
    }

    pub fn baixar(&self, v: Versao, avisar: impl Fn() + Send + 'static) {
        *self.estado() = Estado::Baixando(v.clone(), 0.0);
        let este = self.clone();
        std::thread::spawn(move || {
            let resultado = baixar(&v, |fracao| {
                if let Estado::Baixando(_, f) = &mut *este.estado() {
                    *f = fracao;
                }
                avisar();
            });
            *este.estado() = match resultado {
                Ok(msi) => Estado::Pronta(msi),
                Err(e) => Estado::Erro(format!("Não foi possível baixar a atualização: {e}")),
            };
            avisar();
        });
    }

    /// Devolve o instalador uma única vez, assim que fica pronto.
    pub fn oferecer(&self) -> bool {
        let mut e = self.estado();
        let Estado::Pronta(msi) = &*e else { return false };
        *e = Estado::Oferecida(msi.clone());
        true
    }
}

fn agente() -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    ureq::Agent::config_builder()
        .https_only(true)
        .user_agent(concat!("MyProvenance/", env!("CARGO_PKG_VERSION")))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_per_read(Some(Duration::from_secs(30)))
        .build()
        .new_agent()
}

fn consultar() -> Result<Option<Versao>, String> {
    let mut resposta = agente().get(API).header("Accept", "application/vnd.github+json").call().map_err(|e| e.to_string())?;
    let json = resposta.body_mut().read_to_string().map_err(|e| e.to_string())?;
    interpretar(&json, ATUAL)
}

fn numeros(versao: &str) -> Option<[u32; 3]> {
    let partes: Vec<u32> = versao.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    partes.try_into().ok()
}

/// Resposta da API de Releases → versão mais nova que `atual`, se houver.
fn interpretar(json: &str, atual: &str) -> Result<Option<Versao>, String> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
        body: Option<String>,
        assets: Vec<Asset>,
    }
    #[derive(Deserialize)]
    struct Asset {
        name: String,
        size: u64,
        digest: Option<String>,
        browser_download_url: String,
    }
    let r: Release = serde_json::from_str(json).map_err(|e| format!("resposta inesperada do GitHub ({e})"))?;
    let numero = r.tag_name.trim_start_matches('v').to_owned();
    let nova = numeros(&numero).ok_or_else(|| format!("versão publicada desconhecida: {}", r.tag_name))?;
    if Some(nova) <= numeros(atual) {
        return Ok(None);
    }
    let msi = r.assets.into_iter().find(|a| a.name.ends_with(".msi")).ok_or_else(|| format!("a versão {numero} não tem instalador"))?;
    let sha256 = msi.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).unwrap_or_default().to_lowercase();
    if sha256.len() != 64 || !msi.browser_download_url.starts_with(DOWNLOADS) || msi.size > TAMANHO_MAXIMO {
        return Err(format!("o instalador da versão {numero} não pode ser conferido"));
    }
    Ok(Some(Versao { numero, novidades: r.body.unwrap_or_default(), url: msi.browser_download_url, sha256, tamanho: msi.size }))
}

fn baixar(v: &Versao, progresso: impl FnMut(f32)) -> Result<PathBuf, String> {
    let pasta = std::env::temp_dir().join("MyProvenance");
    fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    // `numero` são só três inteiros (ver `interpretar`): seguro em nome de arquivo.
    let destino = pasta.join(format!("myprovenance-{}.msi", v.numero));
    let resposta = agente().get(&v.url).call().map_err(|e| e.to_string())?;
    receber(resposta.into_body().into_reader(), v, &destino, progresso)?;
    Ok(destino)
}

/// `destino` só passa a existir com o tamanho e o SHA-256 conferidos.
fn receber(origem: impl Read, v: &Versao, destino: &Path, mut progresso: impl FnMut(f32)) -> Result<(), String> {
    let erro = |e: io::Error| e.to_string();
    let mut tmp = tempfile::NamedTempFile::new_in(destino.parent().ok_or("destino sem pasta")?).map_err(erro)?;
    let mut origem = origem.take(v.tamanho + 1);
    let (mut hash, mut lido, mut bloco) = (Sha256::new(), 0u64, vec![0; 64 * 1024]);
    loop {
        let n = origem.read(&mut bloco).map_err(erro)?;
        if n == 0 {
            break;
        }
        hash.update(&bloco[..n]);
        tmp.write_all(&bloco[..n]).map_err(erro)?;
        lido += n as u64;
        progresso(lido as f32 / v.tamanho.max(1) as f32);
    }
    let sha256: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if lido != v.tamanho || sha256 != v.sha256 {
        return Err("o arquivo baixado não confere com o publicado no GitHub e foi descartado".into());
    }
    tmp.as_file().sync_all().map_err(erro)?;
    tmp.persist(destino).map_err(|e| e.error.to_string())?;
    Ok(())
}

static AO_SAIR: OnceLock<PathBuf> = OnceLock::new();

/// Marca o instalador para rodar quando a janela fechar. O Windows não troca um `.exe` em uso.
pub fn instalar_ao_sair(msi: PathBuf) {
    let _ = AO_SAIR.set(msi);
}

/// Chamado pelo `main` depois que a janela fecha.
pub fn concluir() {
    let Some(msi) = AO_SAIR.get() else { return };
    if let Err(e) = std::env::current_exe().and_then(|exe| instalar(msi, &exe)) {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("MyProvenance")
            .set_description(format!("Não foi possível iniciar a atualização: {e}\n\nInstalador: {}", msi.display()))
            .show();
    }
}

/// Um `cmd` oculto, que sobrevive ao app: instala (o Windows pede a permissão de administrador), apaga o `.msi` e
/// reabre o app. Com a permissão negada ou erro na instalação, reabre a versão que já estava instalada.
fn instalar(msi: &Path, exe: &Path) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let sistema = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join("System32");
    // Caminhos vão por variável de ambiente: o `cmd` não reinterpreta `%` ou `&` do valor entre aspas.
    Command::new(sistema.join("cmd.exe"))
        .raw_arg(
            r#"/D /C "start "" /wait "%MP_MSIEXEC%" /i "%MP_MSI%" /passive /norestart /l* "%MP_MSI%.log" & del "%MP_MSI%" & start "" "%MP_EXE%"""#,
        )
        .env("MP_MSIEXEC", sistema.join("msiexec.exe"))
        .env("MP_MSI", msi)
        .env("MP_EXE", exe)
        // O atalho abre o app na pasta de instalação; herdá-la impediria o instalador de trocá-la.
        .current_dir(std::env::temp_dir())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::{Value, json};

    fn release(tag: &str, ajuste: impl FnOnce(&mut Value)) -> String {
        let nome = format!("myprovenance_{}_x64_pt-BR.msi", tag.trim_start_matches('v'));
        let mut v = json!({"tag_name": tag, "body": "Novidades", "assets": [
            {"name": "SHA256SUMS.txt", "size": 100, "digest": null, "browser_download_url": format!("{DOWNLOADS}{tag}/SHA256SUMS.txt")},
            {"name": nome, "size": 3, "digest": format!("sha256:{}", "AB".repeat(32)), "browser_download_url": format!("{DOWNLOADS}{tag}/{nome}")},
        ]});
        ajuste(&mut v);
        v.to_string()
    }

    #[test]
    fn so_oferece_versao_maior_comparando_numeros() {
        for (tag, atual, nova) in [("v1.10.0", "1.9.3", true), ("v1.1.0", "1.1.0", false), ("v1.0.9", "1.1.0", false), ("v2.0.0", "1.99.99", true)] {
            let r = interpretar(&release(tag, |_| {}), atual).unwrap();
            assert_eq!(r.is_some(), nova, "{tag} x {atual}");
        }
        let v = interpretar(&release("v1.2.0", |_| {}), "1.1.0").unwrap().unwrap();
        assert_eq!((v.numero.as_str(), v.sha256), ("1.2.0", "ab".repeat(32)));
        assert!(v.url.ends_with(".msi"));
    }

    #[test]
    fn recusa_instalador_que_nao_da_para_conferir() {
        let recusa = |tag: &str, f: fn(&mut Value)| assert!(interpretar(&release(tag, f), "1.0.0").is_err());
        recusa("v1.1.0", |v| v["assets"][1]["digest"] = Value::Null);
        recusa("v1.1.0", |v| v["assets"][1]["browser_download_url"] = json!("https://exemplo.org/x.msi"));
        recusa("v1.1.0", |v| v["assets"] = json!([]));
        recusa(r"v1.1.0\..\x", |_| {});
    }

    #[test]
    fn arquivo_que_nao_confere_nao_fica_no_disco() {
        let dir = tempfile::tempdir().unwrap();
        let destino = dir.path().join("a.msi");
        // SHA-256 de "abc" (vetor de teste do FIPS 180-2).
        let sha256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".to_owned();
        let v = Versao { numero: "1.1.0".into(), novidades: String::new(), url: String::new(), sha256, tamanho: 3 };
        for errado in ["abd", "ab", "abcd"] {
            assert!(receber(errado.as_bytes(), &v, &destino, |_| {}).is_err(), "{errado}");
            assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0, "{errado}");
        }
        receber("abc".as_bytes(), &v, &destino, |_| {}).unwrap();
        assert_eq!(fs::read(&destino).unwrap(), b"abc");
    }
}
