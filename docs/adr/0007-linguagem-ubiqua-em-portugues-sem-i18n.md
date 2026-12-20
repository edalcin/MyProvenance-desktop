# Linguagem ubíqua em português, do glossário ao schema, sem i18n

Toda a especificação do produto (`definicoes.md`, `Desenvolvimento.md`, esta grilling session) foi conduzida em português, e o `CONTEXT.md` já fixa os termos canônicos em português (Entidade, Atividade, Agente, Registro de Proveniência). Decidimos manter os nomes de campo do JSON exportado e do schema SQLite em português, espelhando o glossário, e a interface só em português, sem suporte a i18n. Motivo: evita a tradução mental constante entre o glossário e o código, e não há requisito de público internacional. Alternativa rejeitada: nomes de campo em inglês (convenção mais comum em JSON/APIs) — rejeitada por quebrar a linguagem ubíqua entre o domínio e o código; revisar se um requisito de i18n surgir no futuro.

**Na v2 desktop**: continua vigente. Vale para os campos do JSON, os tipos e módulos do código Rust e a interface; não há mais schema SQLite.
