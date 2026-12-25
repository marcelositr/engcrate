# Revisão de dependências do beta privado Linux

Estado: revisão do código concluída; medições locais de footprint e inventário completo de licenças ainda dependem de execução Linux pelo responsável.

## Dependências diretas

| Dependência | Uso no produto | Decisão |
|---|---|---|
| jsonschema | Validação em runtime dos schemas Draft 2020-12 versionados para documentos, marcadores de instância e dados do registro. | Manter. Recursos padrão estão desabilitados. O footprint resolvido e o custo de build/binário precisam ser medidos localmente. |
| serde / serde_json | Metadados tipados, registro e contratos JSON da CLI/MCP. | Manter. |
| serde_yaml_ng | Parsing do frontmatter YAML. | Manter. |
| rusqlite 0.40.2 com SQLite incorporada | Índice de busca FTS5 derivado. | Manter conforme ADR 0007; versão exata fixada. |
| tempfile | Arquivo temporário seguro para editor na captura interativa e diretório de staging no mesmo filesystem para criação atômica de projetos. | Manter como dependência de produção. É usado por código em runtime, não somente por testes. Movê-lo para dev-dependencies quebraria esses fluxos. |
| time | Timestamps UTC RFC3339. | Manter. |
| uuid | Identificadores estáveis de instâncias/documentos. | Manter. |

A Fase 5 não introduz nova dependência de runtime.

## Revisão de uso do tempfile

A CLI de produção importa tempfile::Builder em src/main.rs. Ele cria:
- um arquivo Markdown temporário para o editor configurado durante a captura interativa; e
- um diretório temporário ao lado do diretório projects para publicar uma árvore completa de projeto com rename no mesmo filesystem.

Ambas são operações de runtime. Portanto, a dependência permanece em [dependencies]. O código existente de escrita atômica e a proteção contra sobrescrita continuam sendo controles separados; esta revisão não afirma que tempfile, sozinho, torna atômica toda operação do sistema de arquivos.

## Footprint do jsonschema

O lockfile resolve 115 pacotes no total, incluindo pacotes específicos de alvos. jsonschema é dependência de runtime porque o produto valida seus schemas normativos Draft 2020-12. Cargo.toml desabilita os recursos padrão, evitando capacidades opcionais de resolução que o produto não exige.

A contagem de pacotes não é medição de tamanho do binário. Registrar no checkout limpo do beta Linux antes de fechar esta revisão:
- cargo tree -e normal -i jsonschema
- cargo tree -e features -i jsonschema
- cargo build --release --locked, incluindo tempo decorrido
- tamanho em bytes de target/release/engcrate

Não afirmar delta de binário atribuível somente a jsonschema sem build de comparação controlado e registro exato das alterações de código.

## Inventário de licenças

O lockfile não contém expressões de licença. Gerar no Linux o inventário completo de pacotes/licenças resolvidos via Cargo metadata, incluindo pacotes específicos de alvos, e revisar cada expressão quanto à compatibilidade com MIT. Registrar pacotes com metadados ausentes, ambíguos ou incompatíveis em vez de presumir uma licença.

Fonte sugerida dos metadados: cargo metadata --format-version 1 --locked. Nenhuma conclusão global de licença é declarada aqui até a revisão do inventário resolvido. As declarações de licença de dependências diretas na ADR 0007 se limitam àqueles crates e não substituem o inventário transitivo.

## Aceitação

- [x] Uso de tempfile em produção rastreado a dois fluxos de runtime; manter como dependência de produção.
- [x] Finalidade de runtime do jsonschema e recursos padrão desabilitados documentados.
- [x] Cargo.lock versionado e versão do pacote alinhada a 0.2.0-beta.1.
- [ ] Medições Linux da árvore de dependências e do footprint Release registradas.
- [ ] Inventário completo de licenças diretas/transitivas revisado quanto à compatibilidade com MIT.
