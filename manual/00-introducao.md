# Introdução

O MyProvenance registra a proveniência de conjuntos de dados de pesquisa: de onde vieram, quem os produziu, e por quais transformações e análises passaram até o resultado que você cita num artigo ou relatório.

O **MyProvenance Desktop** é um aplicativo para Windows que funciona sem internet e sem conta. Cada Registro de Proveniência é um arquivo `.json` numa pasta do seu computador, a [pasta de dados](instalar.md#pasta-de-dados). Você controla onde os arquivos ficam, faz backup como de qualquer outro arquivo e pode guardá-los numa pasta sincronizada (OneDrive, Dropbox, Google Drive) ou num repositório Git.

## Por que registrar proveniência

- **Reprodutibilidade.** Uma Análise sem o registro de qual Entidade ela usou e qual Processo aplicou não pode ser refeita nem conferida.
- **Confiança.** Quem lê um resultado precisa saber quem o gerou (Agente), com quê (Ferramenta ou Software) e quando.
- **Rastreabilidade.** Um dado suspeito deve poder ser rastreado até a planilha crua e a atividade de coleta que o originou.
- **Atribuição.** Cada Atividade fica associada a um Agente (pessoa, instituição ou software), preservando o crédito.
- **Exigências de periódicos e financiadores.** Declarações de disponibilidade e proveniência de dados são cada vez mais exigidas na submissão de artigos e relatórios de projeto.

## O que significa ser compatível com W3C PROV

O [W3C PROV](https://www.w3.org/TR/prov-overview/) é o modelo padrão para representar proveniência na Web. O MyProvenance não grava PROV-O literalmente, mas cada conceito do aplicativo tem um equivalente direto no modelo, o que permite mapear os dados para PROV quando necessário.

| MyProvenance                                  | W3C PROV                                                                  |
| --------------------------------------------- | ------------------------------------------------------------------------- |
| Entidade                                      | `prov:Entity`                                                             |
| Atividade (Criação / Transformação / Análise) | `prov:Activity`                                                           |
| Agente: Pessoa / Instituição / Software       | `prov:Agent` (`prov:Person` / `prov:Organization` / `prov:SoftwareAgent`) |
| Entidade gerada por uma Atividade             | `prov:wasGeneratedBy`                                                     |
| Atividade usa uma Entidade                    | `prov:used`                                                               |
| Relação com a origem "Derivação"              | `prov:wasDerivedFrom`                                                     |
| Relação com a origem "Revisão"                | `prov:wasRevisionOf`                                                      |
| Atividade realizada por um Agente             | `prov:wasAssociatedWith`                                                  |
| Registro de Proveniência (container do grafo) | `prov:Bundle`                                                             |

Sempre que uma página deste manual menciona um 🔗 **Padrão**, é esse mapeamento em ação.

Os dados de ocorrência e taxonomia do exemplo seguem o [Darwin Core](https://dwc.tdwg.org/) (DwC), o vocabulário padrão de biodiversidade do [TDWG](https://www.tdwg.org/). O [exemplo completo](09-exemplo-completo.md) mostra uma Transformação típica: planilha crua → termos DwC.

## Desktop e versão web

O MyProvenance começou como aplicativo web ([edalcin/MyProvenance](https://github.com/edalcin/MyProvenance)), com contas e compartilhamento pelo servidor. O Desktop mantém o mesmo modelo de dados e as mesmas regras (Rascunho/Finalizado, cardinalidade, Revisão/Derivação), sem servidor. Um Registro exportado em JSON da versão web entra no Desktop pelo [Importar JSON](05-exportar-json.md#importar-json).

## Links oficiais

- [W3C PROV Overview](https://www.w3.org/TR/prov-overview/)
- [W3C PROV-DM (modelo de dados)](https://www.w3.org/TR/prov-dm/)
- [W3C PROV-O (ontologia)](https://www.w3.org/TR/prov-o/)
- [Darwin Core](https://dwc.tdwg.org/)
- [Darwin Core Quick Reference](https://dwc.tdwg.org/terms/)

## Próximos passos

[Instalar e configurar](instalar.md)
