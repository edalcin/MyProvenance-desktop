# Grafo

A aba `Grafo` desenha a linhagem do Registro: Entidades e Atividades ligadas pelas relações de uso e geração.

## O que é e para que serve

Cada Atividade aparece como uma caixa colorida pelo tipo (Criação, Transformação, Análise), com a data, o Agente e o começo da descrição. Cada Entidade aparece como uma caixa com nome e formato; Entidades geradas por `Revisão` têm borda tracejada. As setas vão das Entidades usadas para a Atividade e da Atividade para as Entidades que ela gera.

## Quando usar

Para conferir se a linhagem está completa e correta, achar Entidades soltas, ou mostrar o histórico a alguém.

## Passo a passo

1. No Registro, clique na aba `Grafo` (ao lado de `Registro`).
2. Em `Direção:`, escolha `Esquerda para direita` ou `Cima para baixo`. A direção é gravada no Registro e também vale para o diagrama do [relatório](06-exportar-relatorio-md.md).
3. Navegue com Ctrl+roda do mouse (zoom) e arrastando (mover). `Ajustar à tela` enquadra o grafo inteiro.
4. Clique numa Atividade para abrir o formulário dela no painel à direita. Passe o mouse sobre uma Entidade para ver qual Atividade a gerou.

> 🔗 **Padrão:** o grafo desenha o mapeamento PROV: Entidades (`prov:Entity`), Atividades (`prov:Activity`), `prov:used`, `prov:wasGeneratedBy` e as relações com a origem (`prov:wasDerivedFrom`, `prov:wasRevisionOf`).

> 💡 **Dica:** mudar a direção conta como edição: grave depois para manter a escolha.

## Próximos passos

[Finalizar](04-finalizar.md)
