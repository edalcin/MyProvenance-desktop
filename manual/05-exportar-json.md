# Importar e exportar JSON

O JSON é a cópia completa e portátil de um Registro. No MyProvenance Desktop, ele é também o próprio arquivo do Registro na pasta de dados.

As duas ações ficam no menu `Importar / Exportar`, na barra do topo.

## Exportar JSON

### O que é e para que serve

`Exportar JSON…` salva uma cópia do Registro aberto num lugar que você escolhe: Título, descrição, Entidades, Atividades e Agentes envolvidos. O conteúdo é o mesmo do arquivo da pasta de dados; os nomes dos campos seguem o glossário do domínio, em português.

### Quando usar

Para enviar um Registro a alguém, levá-lo para outro computador, ou guardar uma cópia de segurança fora da pasta de dados.

### Passo a passo

1. Abra o Registro.
2. Clique em `Importar / Exportar` → `Exportar JSON…`.
3. Escolha a pasta e o nome do arquivo (o nome sugerido é o mesmo do arquivo da pasta de dados) e salve.
4. A barra do topo mostra `Exportado:` com o caminho do arquivo.

Exporta o que está na tela, mesmo que ainda não gravado. Funciona em `Rascunho` e em `Finalizado`. Se o Registro na tela não passar na validação do aplicativo, o JSON não é exportado e a barra do topo diz o motivo.

> 🔗 **Padrão:** o JSON é uma serialização direta do `prov:Bundle` e seu conteúdo. Não é PROV-JSON formal, mas cobre os mesmos elementos (Entidades, Atividades, Agentes e as relações entre eles).

> 💡 **Dica:** exportar nunca altera o Registro: não muda o status nem trava nada.

## Importar JSON

### O que é e para que serve

`Importar JSON…` cria Registros novos na pasta de dados a partir de arquivos JSON do MyProvenance:

- **JSON do Desktop** (o que o `Exportar JSON…` gera): entra como está.
- **JSON da versão web**: é convertido para o formato do Desktop. A descrição em HTML vira Markdown.

O arquivo de origem nunca é alterado.

### Quando usar

Para receber um Registro de outra pessoa ou de outro computador, ou para trazer Registros da versão web.

### Passo a passo

1. Clique em `Importar / Exportar` → `Importar JSON…`. Se houver edição pendente, o aplicativo pergunta antes (`Gravar`, `Descartar` ou `Cancelar`).
2. Escolha um ou mais arquivos `.json`.
3. Um resumo mostra os arquivos importados (com o nome do arquivo criado na pasta de dados) e os não importados, com o motivo.

Um arquivo não é importado quando:

- o Registro já está na pasta (mesmo identificador). Para substituir, exclua o Registro e importe de novo;
- o JSON tem problemas (Atividade sem Agente, ciclo, cardinalidade). O resumo lista cada problema, com o nome da Entidade ou Atividade;
- não é um JSON do MyProvenance.

> 💡 **Dica:** copiar o `.json` direto para a pasta de dados e clicar em `Recarregar` também funciona para JSON do Desktop. O `Importar JSON…` confere o arquivo antes e nunca substitui um Registro que já existe.

## Próximos passos

[Relatório e Mermaid](06-exportar-relatorio-md.md)
