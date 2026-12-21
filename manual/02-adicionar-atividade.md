# Adicionar Atividade

Uma Atividade transforma um Registro vazio numa linhagem real: ela liga um Agente às Entidades que usa e às Entidades que gera.

## O que é e para que serve

Toda ação que produz ou transforma dados (coletar, limpar, analisar) é registrada como uma Atividade de um de três tipos: `Criação`, `Transformação` ou `Análise`. Cada Atividade é feita por um `Agente` e declara as Entidades que usa e as que gera. As Entidades são criadas dentro da Atividade que as gera.

## Quando usar

Toda vez que um dado novo entra na linhagem (Criação) ou um dado existente é processado (Transformação ou Análise).

## Passo a passo

O formulário abre num painel à direita, com o Registro ainda visível ao lado.

1. No Registro, clique em `Adicionar Atividade`.
2. Em `Agente responsável`, clique em `Escolha o Agente…` e digite em `Buscar ou criar…`. A lista sugere os Agentes de todos os Registros da pasta de dados, com o número de Registros em que cada um aparece. Se o Agente ainda não existe, clique em `Criar "<nome>"`.
3. Em `Dados do Agente`, confira ou complete `Nome`, `Tipo` (`Pessoa`, `Instituição` ou `Software`), `Afiliação` e `Identificador externo (ORCID, ROR…)`. Ao criar um Agente, esses dados abrem sozinhos.
4. Em `Atividade`, escolha o tipo: `Criação`, `Transformação` ou `Análise`.
5. Preencha `Data/hora (fuso do sistema)` no formato `dd/mm/aaaa hh:mm` e a `Descrição do processo (o que foi feito)`.
6. Marque as `Entidades usadas`. Na Transformação e na Análise, marque 1 ou mais. Na Criação é opcional: deixe vazio quando o dado é a origem da linhagem. `Buscar Entidade…` filtra a lista. Cada Entidade mostra entre parênteses o tipo e a data da Atividade que a gerou, para diferenciar Entidades com o mesmo nome (por exemplo, revisões sucessivas do mesmo arquivo).
7. Preencha os campos do tipo:
    - **Criação**: `Local` e `Ferramenta ou Software` (de onde e com o quê o dado foi originado).
    - **Transformação e Análise**: `Processo` (o que foi feito), `Parâmetros` (pares chave/valor), `Ambiente de execução: sistema operacional` e `Ambiente de execução: pacotes` (pares nome/versão).
8. Em `Entidades geradas`, clique em `Adicionar Entidade gerada` para cada saída e preencha `Nome` (obrigatório), `Formato`, `Licença`, `Localização` e `Descrição do artefato (o que ele contém)`.
9. Se a Atividade usa Entidades, cada Entidade gerada ganha `Relação com a origem`: `Nenhuma`, `Derivação` ou `Revisão`. `Revisão` pede `Revisão de`, a Entidade usada que ela substitui.
10. Com mais de uma Entidade usada ainda sem Revisão, o botão `Revisar Entidades usadas (N)` cria de uma vez uma Entidade gerada para cada uma, já como `Revisão` da respectiva origem e com o mesmo nome.
11. Quando o rodapé do painel mostrar `Pronto para aplicar.`, clique em `Adicionar Atividade`. Se faltar algo, o rodapé diz o quê.
12. Clique em `Gravar` (ou Ctrl+S) para gravar o Registro no arquivo.

> ⚠️ **Atenção:** `Adicionar Atividade` (e `Aplicar`, na edição) muda só a cópia na tela. O arquivo só muda com `Gravar`. Ver [Editar e gravar](03-editar.md).

## Cardinalidade por tipo

- **Criação**: gera 1 ou mais Entidades; usa 0 ou mais Entidades existentes (sem entrada, é a origem da linhagem).
- **Transformação**: usa 1 ou mais Entidades; gera 1 ou mais Entidades.
- **Análise**: usa 1 ou mais Entidades; gera 0 ou mais Entidades (uma Análise pode só verificar dados, sem produzir saída nova).

O aplicativo também recusa ciclos: uma Atividade não pode usar uma Entidade gerada por ela mesma ou por uma Atividade que vem depois dela na linhagem.

> 🔗 **Padrão:** a Atividade é um `prov:Activity`; usar uma Entidade existente é `prov:used`; gerar uma nova é `prov:wasGeneratedBy`; o Agente responsável é `prov:wasAssociatedWith`. `Derivação` mapeia para `prov:wasDerivedFrom` e `Revisão` para `prov:wasRevisionOf`.

> 💡 **Dica:** `Derivação` representa uma Entidade com identidade nova (por exemplo, um subconjunto filtrado). Quando a Transformação altera o arquivo no lugar (mesmo nome, conteúdo novo), use `Revisão`. `prov:wasRevisionOf` é 1:1 com a fonte, por isso o `Revisar Entidades usadas (N)` cria uma Entidade gerada para cada Entidade usada.

> 💡 **Dica:** as duas descrições do formulário são campos diferentes. A `Descrição do processo` é sobre o que foi feito, por exemplo "Padronização de nomes comuns e remoção de duplicatas na planilha bruta". A `Descrição do artefato` é sobre o que aquela Entidade contém, por exemplo "Tabela com 1.240 registros, colunas: espécie, data, coordenadas".

> 💡 **Dica:** os dados de um Agente são compartilhados entre os Registros. Se você editar um Agente que aparece em outros Registros em `Rascunho`, o aplicativo pergunta, ao gravar, se atualiza todos (`Atualizar todos`) ou só este (`Só este`). Registros `Finalizado` nunca mudam.

## Próximos passos

[Editar e gravar](03-editar.md)
