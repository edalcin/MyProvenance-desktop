# MyProvenance

App desktop monousuário para documentar a proveniência (origem, transformação e análise) de conjuntos de dados de pesquisa, sem armazenar os dados em si: apenas os registros descritivos dos eventos, seguindo o modelo W3C PROV (Entidades, Atividades, Agentes).

## Language

### Proveniência

**Registro de Proveniência**:
Container de nível mais alto: um grafo de Entidades e Atividades, com título (obrigatório) e descrição (opcional) próprios. Corresponde a exatamente um arquivo JSON na Pasta de dados, completo em si mesmo: enviar o arquivo é compartilhar o Registro. Pode ter mais de uma Entidade-raiz (Criação) quando Transformações combinam dados de origens diferentes.
_Avoid_: Projeto (reservado ao projeto de pesquisa externo, maior que a ferramenta), Sessão

**Rascunho / Finalizado**:
Os dois estados de um Registro de Proveniência. Rascunho: edição livre de Entidades e Atividades. Finalizado: atingido só por ação explícita do usuário e sem volta; as Entidades e Atividades existentes ficam imutáveis, e só é possível adicionar novas. Título e descrição continuam editáveis. É uma regra do app contra alteração acidental, não uma garantia contra edição do arquivo fora dele.
_Avoid_: Publicado, Bloqueado, Travado

**Entidade**:
Registro de metadados que descreve um artefato/versão de um conjunto de dados (ex.: nome, descrição, formato, localização). Nunca contém o dado de pesquisa em si, apenas informações sobre ele, inseridas manualmente pelo usuário. Toda Entidade é gerada por exatamente uma Atividade do mesmo Registro.
_Avoid_: Dataset (usar só para o dado real, fora do sistema), Arquivo (usar só para o arquivo JSON do Registro)

**Atividade**:
Registro manual, preenchido pelo usuário via formulário, de um processo que usa e/ou gera Entidades, sob responsabilidade de um Agente. Três tipos (Criação, Transformação, Análise), cada um com regra própria de cardinalidade de entrada/saída.
_Avoid_: Evento

**Criação**:
Atividade que gera 1 ou mais Entidades novas; pode opcionalmente usar Entidades de entrada (0+). Sem entradas, é a origem de uma linhagem.

**Transformação**:
Atividade que usa 1 ou mais Entidades existentes e gera 1 ou mais Entidades novas.

**Análise**:
Atividade que usa 1 ou mais Entidades existentes e gera 0 ou mais Entidades novas. A saída (ex.: relatório, figura, resultado estatístico) é opcional e pode ser mais de um artefato.

**Revisão / Derivação**:
As duas relações opcionais que qualificam a origem de uma Entidade gerada. Revisão: a Entidade é uma nova versão de uma Entidade específica, que precisa estar entre as usadas pela Atividade geradora. Derivação: a Entidade foi obtida a partir das entradas, sem ser nova versão de uma delas.

### Agentes

**Agente**:
Quem ou o que é responsável por uma Atividade: Pessoa, Instituição ou Software. Cada Registro leva a própria cópia dos Agentes que usa; a mesma identidade pode aparecer em vários Registros.
_Avoid_: Autor, Usuário

**Cadastro de Agentes**:
Conjunto dos Agentes conhecidos, derivado dos Registros da Pasta de dados e oferecido no autocomplete para evitar redigitação e nomes inconsistentes. Não existe por si só: um Agente sai do cadastro quando nenhum Registro o usa. Se as cópias divergem, vale a do Registro atualizado por último.

### Armazenamento

**Pasta de dados**:
A única pasta ativa, escolhida pelo usuário, cujos arquivos JSON são os Registros de Proveniência que o app mostra. Os arquivos são a fonte de verdade, não uma exportação.
_Avoid_: Banco de dados, Workspace

**Importar JSON**:
Ação explícita que cria um Registro novo na Pasta de dados a partir de um JSON do MyProvenance: o da v2 (como o Exportar gera) entra como está; o da v1 web é convertido. Nunca altera o arquivo de origem nem substitui um Registro existente. Antes de 2026-12-21: "Importar da v1", só para o JSON da v1.
_Avoid_: Upload, Restaurar

**Exportar**:
Gerar, a partir de um Registro, o JSON (mesmo formato do arquivo na Pasta de dados), um relatório Markdown ou um diagrama Mermaid para uso fora do app. Nunca altera nem finaliza o Registro.
