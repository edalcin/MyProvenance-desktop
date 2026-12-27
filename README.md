<p align="center">
  <img src="assets/icone.png" alt="Ícone do MyProvenance" width="128" height="128">
</p>

<h1 align="center">MyProvenance Desktop</h1>

<p align="center">
  <strong>De onde vieram os seus dados, e o que aconteceu com eles.</strong><br>
  Registros de proveniência de dados de pesquisa, em um aplicativo nativo e local para Windows.
</p>

<p align="center">
  <a href="https://github.com/edalcin/MyProvenance-desktop/actions/workflows/ci.yml"><img src="https://github.com/edalcin/MyProvenance-desktop/actions/workflows/ci.yml/badge.svg?branch=main" alt="Situação da CI"></a>
  <a href="https://github.com/edalcin/MyProvenance-desktop/releases/latest"><img src="https://img.shields.io/github/v/release/edalcin/MyProvenance-desktop?label=vers%C3%A3o" alt="Versão mais recente"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4" alt="Windows 10 e 11, x64">
  <img src="https://img.shields.io/badge/Rust-egui-B7410E?logo=rust" alt="Rust com egui">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licen%C3%A7a-GPL--3.0-2EA44F" alt="Licença GPL-3.0"></a>
</p>

<p align="center">
  <a href="https://edalcin.github.io/MyProvenance-desktop/"><strong>Manual do usuário</strong></a> ·
  <a href="#o-que-ele-faz">Recursos</a> ·
  <a href="#instalar">Instalar</a> ·
  <a href="#seus-dados">Seus dados</a> ·
  <a href="#como-funciona-por-dentro">Arquitetura</a> ·
  <a href="#compilar">Compilar</a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/grafo-escuro.png">
  <img src="docs/imagens/grafo-claro.png" alt="Grafo de um Registro: a coleta em campo gera uma planilha, que é limpa e usada em três análises">
</picture>

O MyProvenance documenta o caminho de um conjunto de dados: quem o coletou, como foi transformado e quais análises saíram dele. Você preenche formulários, e o aplicativo desenha a linhagem. Os conceitos seguem o modelo [W3C PROV](https://www.w3.org/TR/prov-overview/).

Ele guarda apenas a descrição dos dados, nunca os dados em si. Cada Registro é um arquivo JSON no seu computador, sem conta nem servidor.

## O que ele faz

### Registre cada etapa

Um Registro reúne **Atividades** (o que foi feito), **Entidades** (os artefatos usados e gerados) e **Agentes** (a pessoa, a instituição ou o software responsável). Clique em uma Atividade para ver os detalhes ao lado: processo, parâmetros, ambiente de execução, entradas e saídas.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/atividade-escuro.png">
  <img src="docs/imagens/atividade-claro.png" alt="Registro aberto, com a lista de Atividades à esquerda e os detalhes de uma Transformação à direita">
</picture>

| Atividade | Usa | Gera | Exemplo |
|---|---|---|---|
| **Criação** | 0 ou mais Entidades | 1 ou mais | Coleta em campo |
| **Transformação** | 1 ou mais | 1 ou mais | Limpeza e mapeamento para Darwin Core |
| **Análise** | 1 ou mais | 0 ou mais | Contagem de ocorrências por localidade |

O aplicativo confere essas regras e recusa ciclos na linhagem.

### Encontre e compartilhe

<table>
  <tr>
    <th width="50%">Lista com busca</th>
    <th width="50%">Importar e exportar</th>
  </tr>
  <tr>
    <td><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/lista-escuro.png">
  <img src="docs/imagens/lista-claro.png" alt="Lista de Registros com título, status, número de Atividades e de Entidades e data de atualização">
</picture></td>
    <td><picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/imagens/exportar-escuro.png">
  <img src="docs/imagens/exportar-claro.png" alt="Menu Importar / Exportar aberto, com as opções de JSON, relatório e Mermaid">
</picture></td>
  </tr>
  <tr>
    <td valign="top">Todos os Registros da pasta de dados, do mais recente ao mais antigo. A busca olha o título e a descrição.</td>
    <td valign="top">Leve um Registro para outro computador em JSON, ou gere um relatório Markdown com diagrama Mermaid. A exportação sai do que está na tela, mesmo sem gravar.</td>
  </tr>
</table>

### E mais

| Área | Recursos |
|---|---|
| **Grafo** | Cores por tipo de Atividade, da esquerda para a direita ou de cima para baixo. <kbd>Ctrl</kbd>+roda dá zoom, arrastar move, e um clique na Atividade abre o formulário. |
| **Versões** | Uma Entidade pode ser marcada como Revisão ou Derivação da sua origem. |
| **Agentes** | Quem já aparece em algum Registro é sugerido nos outros. |
| **Finalizar** | Trava as Atividades e Entidades existentes. Depois disso, só é possível acrescentar novas. Não tem volta. |
| **Gravação** | Só quando você pede, pelo botão ou com <kbd>Ctrl</kbd>+<kbd>S</kbd>. Sair com edição pendente pergunta o que fazer, e o aplicativo avisa se o arquivo mudou fora dele. |
| **Descrição** | Texto em Markdown, com visualização. |
| **Aparência** | Tema claro, escuro ou o do sistema. |
| **Privacidade** | Funciona sem internet. O aplicativo só consulta o GitHub quando você procura atualizações. |

O manual traz um [exemplo completo](https://edalcin.github.io/MyProvenance-desktop/09-exemplo-completo.html), da planilha de campo às análises. É o mesmo das telas acima, com dados fictícios.

## Instalar

**Requisitos:** Windows 10 ou 11, 64 bits.

1. Baixe o `.msi` da [versão mais recente](https://github.com/edalcin/MyProvenance-desktop/releases/latest).
2. Abra o arquivo e siga o assistente. A instalação é para todos os usuários e pede permissão de administrador.
3. O instalador não tem assinatura digital. Se o Windows avisar que protegeu o computador, clique em **Mais informações** e em **Executar assim mesmo**.

Para conferir o arquivo antes de abrir, compare `Get-FileHash <arquivo>.msi` com o `SHA256SUMS.txt` do Release.

**Atualizar:** em **Configurações**, clique em **Procurar atualizações** e depois em **Atualizar agora**. O aplicativo baixa o `.msi`, confere o SHA-256 publicado no GitHub, fecha, instala e reabre. A versão 1.0.0 não tem esse botão: instale o `.msi` novo por cima.

**Desinstalar:** Configurações do Windows > Aplicativos. Atualizar e desinstalar não alteram os seus Registros nem a configuração.

**Vindo da [versão web](https://github.com/edalcin/MyProvenance):** exporte cada Registro como JSON e use **Importar / Exportar > Importar JSON…**.

## Seus dados

| O quê | Onde |
|---|---|
| **Registros** | Um arquivo `.json` para cada um, em `Documentos\MyProvenance`. A pasta pode ser trocada em **Configurações**. |
| **Configuração** | `%APPDATA%\MyProvenance\config.json`, com a pasta de dados e o tema. |

A pasta pode ficar em um serviço de sincronização ou em um repositório Git.

- Trocar a pasta de dados não move os arquivos.
- Só o nível de cima da pasta é lido.
- Arquivos inválidos são ignorados com aviso e nunca alterados.
- Importar recusa um Registro que já está na pasta.

O formato (`schemaVersion: 4`) está descrito na [ADR-0014](docs/adr/0014-v2-formato-json-schemaversion-4.md).

## Como funciona por dentro

Os arquivos JSON são a fonte da verdade: não há banco de dados. O grafo, o relatório e o cadastro de Agentes são sempre derivados deles.

```mermaid
flowchart LR
    P[("Pasta de dados<br/>1 JSON por Registro")] -->|leitura estrita| V["Validação<br/>cardinalidade e ciclos"]
    J["JSON importado<br/>Desktop ou web"] --> V
    V --> E["Registro aberto<br/>cópia de trabalho"]
    E --> G["Grafo"]
    E --> X["Exportação<br/>JSON, Markdown, Mermaid"]
    E -->|Gravar| P
```

| Parte | Responsabilidade |
|---|---|
| [`src/model.rs`](src/model.rs) | Formato do Registro e regras de validação. |
| [`src/store.rs`](src/store.rs) | Leitura da pasta e gravação por arquivo temporário. |
| [`src/importar.rs`](src/importar.rs), [`src/export.rs`](src/export.rs) | Conversão da versão web, relatório e Mermaid. |
| [`src/atualizar.rs`](src/atualizar.rs) | Busca, conferência e instalação de atualizações. |
| [`src/ui`](src/ui) | Telas em [egui](https://github.com/emilk/egui) e grafo nativo, sem WebView. |

## Compilar

Requer Rust estável (edition 2024) e o toolchain MSVC.

```powershell
git clone https://github.com/edalcin/MyProvenance-desktop.git
cd MyProvenance-desktop
cargo run                 # compila e abre
cargo test
cargo build --release     # target\release\myprovenance.exe
```

<details>
<summary>Gerar o instalador</summary>

O `.msi` sai em `target\instalador`:

```powershell
cargo install cargo-packager --version 0.11.8 --locked
cargo build --release
cargo packager --release
```

</details>

<details>
<summary>Publicar uma versão</summary>

1. Atualize `version` no `Cargo.toml` e faça o commit, com o `Cargo.lock`.
2. Envie a tag `v<versão>`. O CI testa, gera o `.msi`, instala e desinstala no runner, e cria o GitHub Release.
3. Escreva as notas do Release: o aplicativo as mostra em **Procurar atualizações**.

O Release precisa ter um só `.msi`: é ele que o aplicativo baixa.

</details>

<details>
<summary>Repositório em drive de rede ou mapeado</summary>

O `cargo` pode falhar com "Permission denied" ou `LNK1104`, porque o `.exe` gerado fica travado. Use um `CARGO_TARGET_DIR` no `C:`. O `cargo packager` não funciona em drive de rede, pois o WiX não lê caminhos UNC: use um clone em disco local.

</details>

## Documentação

- [Manual do usuário](https://edalcin.github.io/MyProvenance-desktop/): também abre pelo botão **Ajuda**. O texto-fonte fica em [`manual/`](manual) e é publicado a cada push no `main` que mexa nele.
- [Glossário](CONTEXT.md): termos do projeto.
- [Decisões de arquitetura](docs/adr).
- [Plano da versão 2](docs/versao2.md) e [próximos passos](docs/proximosPassos.md).

Encontrou um problema ou tem uma ideia? [Abra uma issue](https://github.com/edalcin/MyProvenance-desktop/issues).

## Licença

[GPL-3.0](LICENSE). Os ícones da interface são do [Boxicons](https://boxicons.com) 2.1.4, sob [licença MIT](assets/boxicons/LICENSE-boxicons.txt).
