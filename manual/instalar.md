# Instalar e configurar

O MyProvenance Desktop roda no Windows 10 e 11, 64 bits. A instalação não pede conta nem internet; a internet só é usada quando você procura atualizações.

## Instalar

1. Baixe o `.msi` mais recente em [Releases](https://github.com/edalcin/MyProvenance-desktop/releases/latest).
2. Abra o arquivo e siga o assistente. A instalação é para todos os usuários e pede a permissão de administrador.
3. Abra o MyProvenance pelo menu Iniciar.

> 💡 **Dica:** o instalador não é assinado digitalmente. Se aparecer "O Windows protegeu o computador", clique em `Mais informações` e depois em `Executar assim mesmo`. Confira, se quiser, o SHA-256 do arquivo com o `SHA256SUMS.txt` publicado no mesmo Release.

## Atualizar

1. Clique em `Configurações`, na barra do topo.
2. Em `Atualizações`, clique em `Procurar atualizações`. O aplicativo consulta o GitHub só nesse momento; nenhum dado seu é enviado.
3. Se houver versão nova, as novidades aparecem na tela. Clique em `Atualizar agora`.
4. O aplicativo baixa o instalador, confere o SHA-256, fecha, o Windows pede a permissão de administrador, e o aplicativo reabre atualizado.

Se houver edição não gravada, o aplicativo pergunta antes de fechar (`Gravar`, `Descartar` ou `Cancelar`).

## Desinstalar

Configurações do Windows → `Aplicativos` → MyProvenance → `Desinstalar`. Desinstalar não apaga a pasta de dados nem a configuração.

## Pasta de dados

O aplicativo mostra os Registros de **uma** pasta, a pasta de dados. O padrão é `Documentos\MyProvenance`. O caminho da pasta ativa aparece no canto direito da barra do topo.

- Cada Registro é um arquivo `.json`, com nome no formato `<titulo>-<8 caracteres>.json`.
- Só os arquivos do nível de cima da pasta são lidos (subpastas são ignoradas).
- Arquivos inválidos são ignorados e **nunca alterados**. O aviso `N arquivo(s) ignorado(s)`, na barra do topo, mostra quais são e por quê.
- `Recarregar`, na barra do topo, relê a pasta. Use depois de copiar arquivos para ela por fora do aplicativo.

Para trocar a pasta:

1. Clique em `Configurações`.
2. Em `Pasta de dados`, clique em `Escolher pasta…` e escolha a nova pasta. `Usar a pasta padrão` volta para `Documentos\MyProvenance`.

> ⚠️ **Atenção:** trocar a pasta **não move** os arquivos. Para levar os Registros junto, copie os `.json` para a nova pasta.

> 💡 **Dica:** a pasta pode ficar num drive externo, num drive de rede ou numa pasta sincronizada. Se ela estiver inacessível (drive desconectado, por exemplo), o aplicativo avisa; conecte o drive e clique em `Recarregar`.

## Tema

Os três botões no canto direito da barra do topo alternam entre tema do sistema, claro e escuro. A escolha fica gravada.

## Próximos passos

[Criar registro](01-criar-registro.md)
