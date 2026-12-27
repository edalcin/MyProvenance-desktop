# Próximos Passos

## v2 desktop (Rust/egui, só Windows) — versão 1.4.0

Plano: `docs/versao2.md`. Mapa canônico: [Wayfinder: MyProvenance v2 desktop](https://github.com/edalcin/MyProvenance-desktop/issues/1) (inclui execução até o `.msi` no Release). Estado em 2026-12-21:

- [x] Mapa criado e migrado de `edalcin/MyProvenance` para este repo.
- [x] Viabilidade egui: viável; `docs/research/egui-viabilidade.md`.
- [x] Agentes: embutidos no Registro, cadastro derivado (ADR-0013).
- [x] Repositório: repo novo (este). A v1 não será arquivada por ora (decisão de 2026-12-20).
- [x] Rascunho/Finalizado: continua como regra do app; sem detecção de edição externa (nota na ADR-0003).
- [x] Pasta de dados: uma pasta ativa (padrão `Documentos\MyProvenance`, trocável), "Recarregar", `mtime` antes de gravar (#5).
- [x] Formato JSON v2: `schemaVersion: 4`, mesma linhagem da v1, leitura estrita (ADR-0014, #7).
- [x] Protótipo da Etapa 1 (#8): layout B (telas), gravação explícita com aviso; código só na tag `prototipo-etapa1`; dados reais da v1 passam no leitor v4; `.exe` de 9,65 MB.
- [x] Import do JSON da v1 (#9): só ação explícita "Importar da v1…"; recusa id existente (sem upsert), migração inválida e arquivo v4.
- [x] Etapa 1, crate real (#10): lista (tabela virtualizada + busca), tela do Registro, gravação explícita, conflito de `mtime`, Novo/Finalizar/Excluir, Configurações (pasta), tema. ABNT2 testado na descrição. `.exe` release de 9,19 MB.
- [x] Etapa 2, port da lógica da v1 (#12): `validar` recusa ciclo e violação de cardinalidade/Revisão; `export.rs` gera relatório Markdown e Mermaid (ainda sem botão: Etapa 3). Os 3 Registros reais da v1 continuam válidos.
- [x] Etapa 4, Importar da v1 (#11), código no `main` (commit `ae57278`): botão "Importar da v1…" na Lista (`rfd` múltiplo, resumo); `importar::migrar` = whitelist do zod da v1 + `htmd` + campos novos do v4 → `validar` → arquivo novo. Os 3 Registros reais (export v3 gerado da cópia da base) importam; ciclo, arquivo v4 e id existente são recusados; origem intacta. 27 testes ok. `.exe` release de 9,80 MiB (+`htmd`/`html5ever`). Ticket fechado em 2026-11-08.
- [x] Formulários (#13): **variante B, painel lateral**. Formulário transacional (Aplicar só com `validar` ok), Entidades geradas dentro da Atividade, Finalizado só para ver. Protótipo só na tag `prototipo-formularios`. Config do app restaurado.
- [x] Formulários no `main` (#14): `src/ui/atividade.rs`, painel lateral transacional. "Entidades usadas" com busca e sem `model::descendentes`; data/hora `dd/mm/aaaa hh:mm` no fuso do sistema (grava com offset local); autocomplete de Agente no `model::cadastro` (cópia mais nova vence); depois de Gravar, pergunta "Atualizar todos / Só este" para Agentes editados que outros Registros em Rascunho têm com outros dados (ADR-0013); Finalizado: Atividades gravadas e seus Agentes só para ver. Formulário não aplicado conta como pendência ao sair. 31 testes ok. Smoke com cópia dos 3 Registros reais: busca, descendentes, propagação no disco, Finalizado. `.exe` release de 10,06 MiB.
- [x] Protótipo do grafo (#15): **variante A**, aba "Registro | Grafo"; nós Entidade + Atividade (cor por tipo, Agente como linha); LR/TD grava `direcaoDiagrama`; `egui::Scene` com vista 1:1 e "Ajustar à tela"; clique na Atividade abre o formulário; menu "Exportar" no cabeçalho (Copiar Mermaid, Salvar relatório/Mermaid `.md`). Layout `rust-sugiyama` 1,6 ms no Mestrado Camila. Protótipo só na tag `prototipo-grafo`. Config do app restaurado.
- [x] Etapa 3 no main (#18): `src/ui/grafo.rs` (aba "Registro | Grafo", variante A do #15, reescrita do protótipo); menu "Exportar" no cabeçalho liga `export.rs` (saiu o `allow(dead_code)`). Smoke com cópia dos 3 Registros reais: grafo 1:1 e "Ajustar à tela", LR grava `direcaoDiagrama` e persiste, clique abre o formulário, Salvar Mermaid/relatório via `rfd`. Bug do #14 achado no smoke e corrigido: Atividade importada com `pacotes: []` (ou texto vazio) abria já "alterada" e pedia Gravar/Descartar ao sair; `Form::de` agora normaliza vazios como os widgets. 34 testes ok. `.exe` release de 10,47 MiB (+0,41 com `rust-sugiyama`).
- [x] Glossário e ADRs na v2 (#16): `CONTEXT.md` sem Conta, Papel de Acesso, Área administrativa e modo anônimo; novos termos Cadastro de Agentes, Pasta de dados, Revisão/Derivação, Importar da v1, Exportar. Superadas na v2: ADRs 0001, 0004, 0006, 0009, 0011, 0012 (status no topo). Vigentes: 0002, 0003, 0005, 0007, 0008, 0010 (com nota da v2).
- [x] Etapa 5 (#17): `.github/workflows/ci.yml` testa, compila, gera o `.msi` (`cargo-packager` 0.11.8, WiX 3.11, pt-BR, 4,9 MiB) e o instala/desinstala no runner; a tag `v*` confere a versão do `Cargo.toml` e publica `.msi` + `SHA256SUMS.txt` no GitHub Release. Dependabot mensal (Cargo e Actions). Ícone = logo da v1; versão em Configurações e nas propriedades do `.exe`. Versão **1.0.0**.

- [x] 1.1.0 ([#25](https://github.com/edalcin/MyProvenance-desktop/issues/25)): "Procurar atualizações" em Configurações (`src/atualizar.rs`): consulta o GitHub Releases só no clique; "Atualizar agora" baixa, confere o SHA-256 do GitHub, fecha (com a pergunta de pendência), e um `cmd` oculto roda `msiexec /passive` e reabre o app. Sem assinatura própria (decisão). Também: aviso quando a pasta de dados escolhida não existe; "Importar da v1…" lista todos os problemas com o nome da Entidade/Atividade (`model::problemas`).
- [x] 1.1.1: a aba Grafo abria em branco em Registro grande, porque a vista começava no canto da caixa do layout; agora começa no primeiro nó (`vista_inicial`). "Ajustar à tela" cabe em grafo de qualquer tamanho.
- [x] 1.1.2: com o formulário da Atividade aberto, a lista era desenhada por cima do painel. Agora o resumo quebra linha na largura da coluna (`Label::wrap`, o `Grid` não quebra sozinho) e a coluna esquerda é recortada na borda do painel (`shrink_clip_rect`).
- [x] 1.2.0: clicar no texto da Atividade na lista abre os detalhes no painel, só para ver (`detalhes` em `src/ui/atividade.rs`), com "Editar" e "Fechar" no topo. Finalizado usa a mesma visualização, no lugar do formulário desabilitado. No Grafo, o clique continua abrindo o formulário.
- [x] 1.3.0: botão "Sobre" na barra do topo abre um modal com autor, versão, data do build e link do repositório. Autor, versão e repositório vêm do `Cargo.toml`; a data (`DATA_BUILD`, `dd/mm/aaaa` UTC) vem do `build.rs`, que respeita `SOURCE_DATE_EPOCH` e roda de novo só quando o `Cargo.toml` (ou o ícone) muda.
- [x] 1.4.0: menu "Importar / Exportar" na barra do topo substitui o botão "Importar da v1…" da Lista e o menu "Exportar" do Registro. "Importar JSON…" aceita o JSON da v2 (leitura estrita, sem alteração) e o da v1 (migrado); passa por `Ir::Importar`, com a pergunta de pendência. "Exportar JSON…" grava `store::para_gravar` da cópia de trabalho, validado (smoke: export idêntico ao arquivo, import numa pasta vazia idêntico ao export). Botão "Ajuda" abre https://edalcin.github.io/MyProvenance-desktop/. Glossário: "Importar da v1" virou "Importar JSON"; "Exportar" inclui o JSON.
- [x] Manual do usuário (2026-12-21): `manual/` + `mkdocs.yml` vieram de `edalcin/MyProvenance` e foram reescritos para o Desktop (páginas novas `instalar.md` e `grafo.md`; nomes de arquivo antigos mantidos por causa dos links). Publicado em https://edalcin.github.io/MyProvenance-desktop/ pelo `manual.yml` (GitHub Pages deste repo, a cada push no manual; `mkdocs build --strict`). O repo da v1 está **arquivado** (Actions não rodam lá): ele foi desarquivado uma vez para trocar o site antigo, https://edalcin.github.io/MyProvenance/, por um redirecionamento que mantém o caminho da página, e arquivado de novo. Sem imagens ainda: a v1 só tinha marcadores de screenshot.
- [x] README com ícone e telas (2026-12-27): imagens em `docs/imagens/`, tema claro e escuro, tiradas do app 1.4.0 com os Registros fictícios do exemplo do manual. O manual continua sem imagens.

**Para depois**: o instalador não leva os avisos de licença das crates Rust. Atualizar `egui`, `eframe` e `egui_extras` sempre juntos (PRs do Dependabot).

**Testar a atualização**: compilar uma cópia com `version` menor no `Cargo.toml`; ela acha o Release publicado. O log do `msiexec` fica em `%TEMP%\MyProvenance`.

**Armadilhas do instalador**: o `UpgradeCode` vem do nome do binário (`myprovenance`); renomeá-lo quebra a atualização. O WiX ignora o `target` dos `resources` do `cargo-packager`: dois arquivos com o mesmo nome colidem (ICE30). `cargo packager` não roda no `S:` (UNC); usar cópia em `C:`.

**Dados de teste**: SQLite da v1 em `S:\appsdata\myprovenance\myprovenance.sqlite`, **só leitura**. Copiar o `.sqlite` e o `-wal` para fora do drive e ler a cópia. Para ter Registros reais na v2: gerar o export v3 da cópia (como o `gerarJsonExportado` da v1) e usar "Importar da v1…". Atalho: os 3 Registros já em v4 estão em `OMPtemp\etapa4\dados`; copiar a pasta antes do smoke. Build no `S:`: usar `CARGO_TARGET_DIR=C:/Users/EDalcin/AppData/Local/cargo-target/myprovenance` (o `.exe` fica travado no drive mapeado). `cargo clippy` não está instalado. O Malwarebytes põe em quarentena o `build-script-build.exe` do `serde_core` 1.0.230 (`Malware.AI`, heurística; falso positivo): o build local falha com "couldn't read `…/private.rs`". Até haver exclusão para a pasta do `CARGO_TARGET_DIR`, testar localmente com os blocos `serde`/`serde_core`/`serde_derive` 1.0.229 no `Cargo.lock` e devolver o lock antes do commit; o CI usa o lock real.

**Smoke de UI**: diálogo "Salvar como" do `rfd`: campo do nome = `auto_id 1001`. accesskit expõe os widgets do egui ao UI Automation; `uv run --no-project --with pywinauto --with pillow python <script>` dirige o app e o diálogo do `rfd` (campo "Nome do arquivo" = `auto_id 1148`). Debug build: `Application.start(exe, wait_for_idle=False)`. O `set_focus` pode travar se outra janela tem o foco. Botão fora da área visível (painel com rolagem): `click_input` erra em silêncio; usar `.invoke()`. Antes do smoke, apontar `pastaDados` em `%APPDATA%\MyProvenance\config.json` para uma pasta em OMPtemp e restaurar o config depois.

**Como publicar uma versão:** ver "Build" no `README.md`.

## Convivência com a v1 web

Decisão de 2026-12-20: `edalcin/MyProvenance` **não** será arquivado; os dois projetos coexistem por um tempo. A passagem de dados continua só da v1 para a v2 ("Importar da v1…").

## Referência v1

Código e testes da v1 (spec do port): https://github.com/edalcin/MyProvenance/tree/main/src/lib
