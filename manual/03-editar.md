# Editar e gravar

Nem tudo num Registro é imutável, mas o que pode ser editado depende do status do Registro. E nada muda no arquivo até você gravar.

## Gravar

A gravação é sempre explícita:

- `Gravar`, no cabeçalho do Registro, ou Ctrl+S, grava a cópia da tela no arquivo `.json`.
- Enquanto houver edição não gravada, o cabeçalho mostra `não gravado`.
- Ao sair do Registro, trocar de tela, importar ou fechar o aplicativo com edição pendente, ele pergunta: `Gravar`, `Descartar` ou `Cancelar`. Um formulário de Atividade aberto e não aplicado também conta como pendência.

> 💡 **Dica:** se outro programa (Dropbox, Git, um editor) alterou o arquivo depois que o aplicativo o leu, `Gravar` avisa (`O arquivo mudou fora do app`) e deixa escolher entre `Sobrescrever`, `Recarregar (perde as minhas edições)` ou `Cancelar`. Nada é sobrescrito sem você decidir.

## O que pode ser editado

- **Título e descrição**: em qualquer status, inclusive `Finalizado`.
- **Atividades e as Entidades que elas geram**: livres enquanto o Registro está em `Rascunho`. Depois de finalizado, as Atividades já gravadas ficam só para ver; ainda dá para adicionar Atividades novas.

## Passo a passo

1. Para mudar título ou descrição, edite direto na tela do Registro e clique em `Gravar`.
2. Para ver uma Atividade, clique no texto dela na lista: os detalhes abrem no painel à direita, só para leitura.
3. Para editar, clique em `Editar` no topo do painel, altere os campos e clique em `Aplicar`. `Cancelar` descarta as mudanças do formulário.
4. Para excluir uma Atividade, abra-a em edição e clique em `Excluir Atividade`. As Entidades que ela gera são removidas junto. O botão fica desabilitado quando outra Atividade usa uma dessas Entidades (passe o mouse para ver qual).
5. Clique em `Gravar`.

> 🔗 **Padrão:** editar título e descrição não altera o grafo PROV do Registro (`prov:Bundle`); editar uma Atividade em rascunho corrige o `prov:Activity` antes de ele ser considerado definitivo.

> ⚠️ **Atenção:** depois de `Finalizar`, não dá mais para editar nem excluir as Atividades e Entidades existentes, só adicionar novas. Não há como desfazer essa trava. Ver [Finalizar](04-finalizar.md).

## Próximos passos

[Grafo](grafo.md)
