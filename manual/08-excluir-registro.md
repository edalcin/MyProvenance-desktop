# Excluir registro

Excluir um Registro apaga o arquivo dele da pasta de dados.

## O que é e para que serve

`Excluir` remove o Registro e, com ele, todas as suas Entidades, Atividades e o vínculo com os Agentes. Os Agentes continuam nos outros Registros em que aparecem.

## Quando usar

Quando o Registro (e tudo que ele documenta) não é mais necessário: um Registro de teste, ou um duplicado criado por engano. Para um Registro válido, [exporte o JSON](05-exportar-json.md#exportar-json) antes.

## Passo a passo

1. No Registro, clique em `Excluir`, no canto direito do cabeçalho.
2. Confirme em `Excluir`. O aviso lembra que o arquivo `.json` é apagado da pasta de dados.
3. O Registro some da lista.

> 🔗 **Padrão:** excluir remove o `prov:Bundle` inteiro e tudo que ele contém.

> ⚠️ **Atenção:** o aplicativo não tem lixeira nem desfazer. Se a pasta de dados estiver numa pasta sincronizada (OneDrive, Dropbox, Google Drive), o serviço costuma guardar os arquivos apagados por um tempo; fora disso, só um backup traz o Registro de volta.

## Próximos passos

[Exemplo completo](09-exemplo-completo.md)
