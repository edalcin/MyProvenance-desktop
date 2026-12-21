# Criar registro

Todo trabalho no MyProvenance começa criando um Registro de Proveniência: o container que vai reunir Entidades, Atividades e Agentes de uma linhagem.

## O que é e para que serve

Um Registro de Proveniência agrupa toda a linhagem de um conjunto de dados: da fonte original até os resultados de análise, com cada passo intermediário documentado como uma Atividade. Ele nasce em estado `Rascunho`, editável livremente, e pode depois ser `Finalizado` (ver [Finalizar](04-finalizar.md)).

## Quando usar

Sempre que você inicia o rastreamento de um novo conjunto de dados: uma nova coleta, um novo estudo, ou a documentação retroativa de um pipeline já existente.

## Passo a passo

1. Clique em `Novo Registro`, na barra do topo.
2. Digite o `Título` (obrigatório) e clique em `Criar` (ou tecle Enter).
3. O Registro abre na tela, com o status `Rascunho`. O arquivo `.json` já foi criado na [pasta de dados](instalar.md#pasta-de-dados).
4. Escreva a descrição no campo `Descrição em Markdown`, logo abaixo do título. Ela aceita Markdown (títulos, negrito, listas, links); `Visualizar` mostra o texto formatado e `Editar` volta para o texto.
5. Clique em `Gravar` (ou Ctrl+S). Enquanto houver edição não gravada, o cabeçalho mostra `não gravado`.

O botão `Registros`, no topo da tela do Registro, volta para a lista. A lista tem busca no título e na descrição e mostra primeiro os Registros atualizados mais recentemente.

> 🔗 **Padrão:** criar o Registro cria o `prov:Bundle` que vai conter toda a linhagem, ainda vazio, sem Entidades nem Atividades.

> 💡 **Dica:** `Título` e descrição podem ser editados a qualquer momento, mesmo depois de o Registro ser finalizado. Ver [Editar e gravar](03-editar.md).

## Próximos passos

[Adicionar Atividade](02-adicionar-atividade.md)
