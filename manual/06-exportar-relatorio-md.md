# Relatório e Mermaid

O relatório em Markdown é a versão do Registro legível por pessoas: pronta para anexar a um artigo, a um repositório de dados ou a um e-mail.

## O que é e para que serve

No menu `Importar / Exportar`, com um Registro aberto:

- `Salvar relatório (.md)…` gera `<titulo>-relatorio.md`: título, descrição, status, data da exportação, o diagrama Mermaid da linhagem, e as tabelas de Entidades, da linha do tempo de Atividades (com Agente, Entidades usadas e geradas, e detalhes como Processo e Parâmetros) e dos Agentes envolvidos. O rodapé traz o crédito "Relatório de proveniência gerado pelo MyProvenance" e o link do repositório.
- `Salvar Mermaid (.md)…` gera `<titulo>-diagrama.md` só com o diagrama.
- `Copiar Mermaid` copia o código do diagrama para a área de transferência, para colar num documento, num README do GitHub ou no [Mermaid Live Editor](https://mermaid.live).

## Quando usar

Quando você precisa comunicar a proveniência de um dataset a quem não vai abrir o MyProvenance: revisores, colaboradores, ou como anexo de um repositório de dados.

## Passo a passo

1. Abra o Registro.
2. Clique em `Importar / Exportar` → `Salvar relatório (.md)…`.
3. Escolha a pasta e salve.
4. Abra o arquivo em qualquer visualizador de Markdown que desenhe Mermaid (GitHub, VS Code, Obsidian) para ver o resultado.

O diagrama sai na direção escolhida na aba [Grafo](grafo.md) (`Esquerda para direita` ou `Cima para baixo`). Assim como o JSON, o relatório usa o que está na tela, mesmo sem gravar.

> 🔗 **Padrão:** o diagrama do relatório desenha as mesmas relações do mapeamento PROV: Entidades, Atividades, `prov:used`/`prov:wasGeneratedBy` e as relações com a origem (`Derivação`/`Revisão`).

> 💡 **Dica:** gerar o relatório não altera nem finaliza o Registro.

## Próximos passos

[Compartilhar](07-compartilhar.md)
