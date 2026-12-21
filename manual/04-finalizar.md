# Finalizar

Finalizar transforma o Registro de um rascunho editável num documento histórico imutável.

## O que é e para que serve

O botão `Finalizar` muda o status do Registro de `Rascunho` para `Finalizado`. A partir daí, as Entidades e Atividades já registradas ficam travadas: não podem mais ser editadas nem excluídas. Ainda dá para adicionar Atividades novas ao final da linhagem. `Título` e descrição continuam editáveis.

## Quando usar

Quando a linhagem documentada até aquele ponto está correta e você quer garantir que ela não será reescrita depois. Por exemplo, antes de citar o Registro num artigo ou de enviá-lo a alguém como referência.

## Passo a passo

1. No Registro em `Rascunho`, clique em `Finalizar`, no cabeçalho.
2. Confirme em `Finalizar`. Edições pendentes são gravadas junto.
3. O selo no cabeçalho muda para `Finalizado`, e a data de finalização aparece abaixo do título.
4. Clicar numa Atividade gravada mostra só os detalhes. `Adicionar Atividade` continua disponível.

> 🔗 **Padrão:** finalizar congela o `prov:Bundle`: o grafo de proveniência documentado até aquele ponto passa a ser tratado como registro histórico estável.

> ⚠️ **Atenção:** é uma decisão deliberada e sem volta: não existe botão para voltar a `Rascunho`. Exportar (JSON, relatório ou Mermaid) **não** finaliza o Registro; finalizar é sempre uma ação explícita.

> 💡 **Dica:** num Registro finalizado, os dados dos Agentes que já estão no histórico também ficam fixos. Se você editar o mesmo Agente em outro Registro, este não muda.

## Próximos passos

[Importar e exportar JSON](05-exportar-json.md)
