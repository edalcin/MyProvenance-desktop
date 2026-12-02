# MyProvenance desktop (v2)

App desktop stand-alone (Windows x64, Rust/egui) para Registros de Proveniência em JSON. Sucessor da v1 web: https://github.com/edalcin/MyProvenance

Status: Etapas 1–4 feitas (lista + Registro com gravação explícita, formulários de Atividade no painel lateral, grafo nativo na aba "Grafo", Exportar relatório/Mermaid `.md`, "Importar da v1…"). Falta a Etapa 5 (`.msi` no GitHub Release). Plano em `docs/versao2.md`, estado em `docs/proximosPassos.md`.

## Uso

- **Lista**: tabela com busca; clique numa linha abre o Registro. "Importar da v1…" lê JSON exportado pela v1 web.
- **Registro**: abas "Registro" (título, descrição Markdown, Atividades) e "Grafo" (Entidades e Atividades; Ctrl+roda = zoom, arrastar = mover; clique numa Atividade abre o formulário). A direção do grafo (esquerda→direita / cima→baixo) é gravada no Registro.
- **Exportar** (cabeçalho do Registro): Copiar Mermaid, Salvar relatório (.md), Salvar Mermaid (.md). Exporta o que está na tela, mesmo sem gravar.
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

Repo em drive de rede/mapeado (ex.: `S:`): o `cargo` pode falhar com "Permission denied" ou `LNK1104` porque o `.exe` gerado fica travado. Use um `CARGO_TARGET_DIR` no `C:`.

## Licenças de terceiros

- Ícones: [Boxicons](https://boxicons.com) 2.1.4, MIT (`assets/boxicons/LICENSE`).
