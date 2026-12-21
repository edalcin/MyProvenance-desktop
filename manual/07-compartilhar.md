# Compartilhar

O MyProvenance Desktop não tem servidor nem contas: compartilhar é compartilhar arquivos. Há três caminhos, conforme o que a outra pessoa vai fazer com o Registro.

## Enviar uma cópia

Para alguém que vai continuar o trabalho no MyProvenance dela:

1. [Exporte o JSON](05-exportar-json.md#exportar-json) do Registro.
2. Envie o arquivo (e-mail, mensageiro, pendrive).
3. A pessoa usa [Importar JSON](05-exportar-json.md#importar-json) no computador dela.

A partir daí, as duas cópias são independentes: edições de um lado não chegam ao outro.

## Mostrar o resultado

Para quem só precisa ler a proveniência, sem instalar nada: envie o [relatório em Markdown](06-exportar-relatorio-md.md) ou publique-o junto com os dados (num repositório GitHub, Zenodo ou similar). O GitHub desenha o diagrama Mermaid do relatório direto na página.

## Pasta compartilhada

Para uma equipe que mantém os mesmos Registros: aponte a [pasta de dados](instalar.md#pasta-de-dados) de cada pessoa para a mesma pasta sincronizada (OneDrive, Dropbox, Google Drive) ou de rede.

- Clique em `Recarregar` para ver o que os outros gravaram.
- Se alguém gravou o mesmo Registro depois que você o abriu, `Gravar` avisa (`O arquivo mudou fora do app`) e pergunta se sobrescreve ou se recarrega. Nada é sobrescrito sem você decidir.
- Combine quem edita cada Registro: duas pessoas editando o mesmo Registro ao mesmo tempo obrigam uma delas a refazer as edições.

> ⚠️ **Atenção:** quem tem acesso à pasta pode editar e excluir os arquivos. O controle de acesso é o da própria pasta (permissões do Windows, do OneDrive etc.).

> 🔗 **Padrão:** compartilhar não altera o grafo de proveniência (`prov:Bundle`): quem recebe tem exatamente as mesmas Entidades, Atividades e Agentes.

> 💡 **Dica:** um Registro `Finalizado` é a melhor forma de enviar uma referência: quem o recebe não consegue alterar o histórico pelo aplicativo.

## Próximos passos

[Excluir registro](08-excluir-registro.md)
