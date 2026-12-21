# MyProvenance desktop (v2)

App desktop stand-alone (Windows x64, Rust/egui) para Registros de Proveniência em JSON. Sucessor da v1 web: https://github.com/edalcin/MyProvenance

Status: versão 1.4. Plano em `docs/versao2.md`, estado em `docs/proximosPassos.md`.

**Manual do usuário**: https://edalcin.github.io/MyProvenance/ (texto-fonte em `manual/`, MkDocs Material; o botão "Ajuda" do app abre o manual). O workflow `manual.yml` confere o build (`mkdocs build --strict`); quem publica é o `docs.yml` do repositório `edalcin/MyProvenance`, com checkout deste repositório (diário, ou na hora com `gh workflow run docs.yml -R edalcin/MyProvenance`).

## Instalação (Windows 10/11, 64 bits)

1. Baixe o `.msi` em [Releases](https://github.com/edalcin/MyProvenance-desktop/releases/latest).
2. Abra o arquivo. O instalador não é assinado, então o Windows pode mostrar "O Windows protegeu o computador": clique em **Mais informações** e depois em **Executar assim mesmo**. Para conferir o arquivo antes, compare `Get-FileHash <arquivo>.msi` com o `SHA256SUMS.txt` do Release.
3. Siga o assistente. A instalação é para todos os usuários e pede permissão de administrador.

**Atualizar**: em Configurações, clique em "Procurar atualizações" e depois em "Atualizar agora". O app baixa o `.msi`, confere o SHA-256 publicado no GitHub, fecha, instala (o Windows pede a permissão de administrador) e reabre. O app só consulta o GitHub quando você clica. A versão 1.0.0 não tem esse botão: instale o `.msi` novo por cima. **Desinstalar**: Configurações do Windows → Aplicativos. Nenhum dos dois altera os seus Registros nem a configuração.

**Vindo da v1 web**: exporte cada Registro como JSON na v1 e use Importar / Exportar → "Importar JSON…".

## Uso

- **Lista**: tabela com busca; clique numa linha abre o Registro.
- **Registro**: abas "Registro" (título, descrição Markdown, Atividades) e "Grafo" (Entidades e Atividades; Ctrl+roda = zoom, arrastar = mover; clique numa Atividade abre o formulário). A direção do grafo (esquerda→direita / cima→baixo) é gravada no Registro.
- **Importar / Exportar** (barra do topo): "Importar JSON…" cria Registros novos a partir de JSON deste app ou da v1 web (recusa Registro que já está na pasta). Com um Registro aberto: Exportar JSON… (o mesmo formato do arquivo gravado), Salvar relatório (.md), Salvar Mermaid (.md), Copiar Mermaid. Exporta o que está na tela, mesmo sem gravar.
- **Ajuda** abre o manual (https://edalcin.github.io/MyProvenance/); **Sobre** mostra autor, versão, data do build e repositório.
- **Gravar**: explícito (botão ou Ctrl+S); sair com edição pendente pergunta Gravar/Descartar/Cancelar.

## Dados

- **Pasta de dados**: padrão `Documentos\MyProvenance`, trocável em Configurações (trocar não move arquivos). Um `.json` por Registro (`schemaVersion: 4`, ADR-0014). Só o nível de cima da pasta é lido; arquivos inválidos são ignorados com aviso e nunca alterados.
- **Configuração**: `%APPDATA%\MyProvenance\config.json` (`pastaDados`, `tema`).

## Build

Requer Rust estável (edition 2024) e o toolchain MSVC.

```powershell
cargo run                 # debug
cargo test
cargo build --release     # target\release\myprovenance.exe, CRT estático (.cargo/config.toml)
```

Instalador (`.msi` em `target\instalador`):

```powershell
cargo install cargo-packager --version 0.11.8 --locked
cargo build --release
cargo packager --release
```

Publicar uma versão: atualizar `version` no `Cargo.toml`, commitar (com o `Cargo.lock`) e enviar a tag `v<versão>`. O CI testa, gera o `.msi`, instala e desinstala no runner, e cria o GitHub Release. Depois, escreva as notas do Release: o app as mostra em "Procurar atualizações". O Release precisa ter um só `.msi`: é ele que o app baixa.

Repo em drive de rede/mapeado (ex.: `S:`): o `cargo` pode falhar com "Permission denied" ou `LNK1104` porque o `.exe` gerado fica travado. Use um `CARGO_TARGET_DIR` no `C:`. O `cargo packager` não funciona em drive de rede (o WiX não lê caminhos UNC): use um clone em disco local.

## Licença

[GPL-3.0](LICENSE).

## Licenças de terceiros

- Ícones: [Boxicons](https://boxicons.com) 2.1.4, MIT (`assets/boxicons/LICENSE-boxicons.txt`).
