# Contrato dos comandos da CLI

Este documento cobre os comandos implementados e seus contratos de saída humana/JSON. Busca, índice derivado e servidor MCP somente leitura estão integrados à `main`. Importação e exportação estão integradas à versão `1.0.0-beta.1` na `main`. A candidata foi validada no Linux; a CI permanece pausada.

## Comandos

- `init [CAMINHO]`: inicializa uma instância vazia, cria `.engcrate/instance.json`, a estrutura e os oito modelos, e registra a instância. Recusa diretório não vazio e não altera silenciosamente a seleção padrão.
- `capture [TEXTO]`: captura somente o corpo Markdown em `inbox/`. Sem TEXTO, lê stdin ou abre o editor configurado (`VISUAL`, depois `EDITOR`). Gera frontmatter, UUID, datas UTC RFC3339, título da primeira linha não vazia e nome automaticamente. Não pergunta classificação.
- `today [--json]`: lê a instância ativa sem consultar o índice de busca. Mostra todas as capturas válidas em `inbox/`, ordenadas por `created_at` decrescente, e os projetos ativos em `projects/`. Para este comando, projeto ativo é aquele que possui um arquivo regular `state.md` no seu diretório. Não modifica arquivos.
- `search <consulta> [--project <slug>] [--type <tipo>] [--limit <1..100>] [--json]`: pesquisa título, corpo Markdown, tags e metadados de projeto usando o índice FTS5 local. Os termos são tokens literais unidos por OR; pontuação e operadores FTS/SQL não são executados. A busca ignora caixa e diacríticos. O limite padrão é 10 resultados e o máximo é 100. O ranking BM25 usa peso 8 para título, 1 para corpo, 3 para tags e 2 para projeto.
- `index rebuild [--json]`: descarta o conteúdo atual do índice derivado e o reconstrói a partir dos arquivos Markdown válidos. Não exclui nem reescreve Markdown.
- `instance register <CAMINHO> [--label RÓTULO]`: confere o marcador de uma instância existente e a registra.
- `instance recover <CAMINHO> [--label RÓTULO]`: valida a instância informada, preserva byte a byte o registro existente e inválido em um backup com nome exclusivo e o substitui atomicamente por um registro versão 1 contendo somente essa instância como ativa. Recusa registro ausente ou válido. As outras instâncias precisam ser registradas novamente, uma a uma.
- `instance list [--json]`: lista instâncias registradas e identifica a seleção padrão.
- `instance use <UUID>`: define a instância padrão.
- `instance current [--json]`: mostra a instância resolvida nesta execução.
- `project new <slug>`: cria `projects/<slug>/state.md` e as pastas `decisions/` e `notes/`.
- `project status <slug> [--json]`: lê e apresenta `projects/<slug>/state.md`, sem editar.
- `decision new <projeto> <slug>`: cria uma decisão proposta na pasta `decisions/` de um projeto existente.
- `note new <projeto> <slug>`: cria uma nota `project-note` em `notes/`. O corpo Markdown vem de stdin ou do editor configurado por `VISUAL` / `EDITOR`. A primeira linha não vazia vira título; o slug vira nome do arquivo. Não sobrescreve uma nota existente.
- `import <ORIGEM> [--apply] [--json]`: importa diretório Markdown genérico ou vault Obsidian. Dry-run é o padrão; `--apply` aplica explicitamente um plano sem colisões. O relatório lista entradas importadas, convertidas e excluídas, wikilinks não resolvidos, frontmatter desconhecido e avisos de anexos. A inspeção da origem é limitada a 4.096 entradas de filesystem, 32 níveis de diretório, 500 arquivos Markdown, 1 MiB por arquivo Markdown e 256 MiB de bytes lidos no total. A inspeção dos anexos já existentes no destino é limitada a 4.096 entradas e 32 níveis. Exceder um orçamento global aborta o planejamento. `import recover <JOURNAL>` retoma o roll-forward idempotente a partir de um journal versão 2 retido. Os payloads são verificados por tamanho em bytes e SHA-256; payloads preparados ausentes só são aceitos quando o destino já corresponde aos dois valores registrados. Um journal pendente bloqueia leitores e escritores normais de conteúdo até a recuperação terminar.
- `export <DESTINO> [--apply] [--json]`: planeja uma cópia independente em Markdown e anexos. Dry-run é o padrão e não cria o destino; `--apply` publica a árvore planejada. O diretório-pai do destino precisa existir previamente. O destino pode não existir ou ser um diretório vazio já existente; destinos não vazios são recusados, portanto exportações repetidas não sobrescrevem a cópia anterior. A varredura da exportação é limitada a 4.096 entradas de filesystem e 32 níveis de diretório; exceder qualquer limite aborta o planejamento. A instância de origem não é modificada.
- `validate [--strict] [--json]`: valida schemas dos documentos, campos obrigatórios, consistência entre tipo e diretório, nomes kebab-case, links relativos, caminhos reservados, caminhos/nomes/conteúdo dos anexos, limite de 10 MiB por arquivo e padrões heurísticos de segredo. Avisa sobre divergência de extensão e total agregado de anexos acima de 100 MiB. Achados de segredo informam somente caminho, linha e categoria, nunca o valor. Destinos relativos ausentes e possíveis segredos são avisos; `--strict` promove avisos a erros. Não grava na instância.
- `doctor [--json]`: informa caminho, estado e validade do registro, quantidade de instâncias, UUID padrão e explica qual instância foi selecionada e por qual origem. Problemas incluem causa e correção sugerida. Se o registro não puder ser inspecionado ou lido, restaure o acesso ao sistema de arquivos e confirme que o caminho aponta para um arquivo regular que não seja symlink antes de tentar a recuperação. `instance recover <CAMINHO>` só se aplica a um registro existente cujos bytes podem ser lidos, mas são inválidos; se o registro estiver ausente, use `instance register <CAMINHO>`.
- `version [--json]`: informa a versão do produto, a versão do formato de conteúdo e a versão interna independente `index_schema_version` (atualmente `2`).

- `mcp`: inicia o servidor MCP local, somente leitura via stdio. O processo resolve uma instância ativa na inicialização e expõe somente as oito ferramentas de leitura documentadas. Veja o [contrato do servidor MCP](mcp.md).

Qualquer comando pode receber `--instance <CAMINHO|UUID>` antes do comando. Essa opção substitui `ENGCRATE_INSTANCE`, a descoberta pelo diretório ancestral e o padrão do registro. Seleção explícita ou variável de ambiente inválida falha sem fallback silencioso. Operações read-modify-write do registro usam lock exclusivo de arquivo da biblioteca padrão em Rust 1.89 ou superior; em Unix, o lock é aberto sem seguir symlinks e com modo 0600.

## Contratos JSON estáveis

As chaves abaixo são campos estáveis da saída de cada comando:

- `today --json`: `{captures, active_projects, warnings}`. Capturas usam `{path, title, created_at}` (mais recente primeiro, sem limite artificial de quantidade); projetos usam `{slug, path, title, body}` (ordenados por slug). Se a instância não resolver ou a leitura falhar, os arrays continuam presentes e é adicionada a chave `error`.
- `search --json`: `{query, index_schema_version, project, type, limit, indexed_documents, skipped_documents, scan_complete, updated_documents, removed_documents, index_rebuilt, results, warnings}`. Cada resultado usa `{path, title, type, project, tags, snippet}`. Erros preservam as chaves do envelope e adicionam `error` e `suggested_action`.
- `index rebuild --json`: `{index_path, index_schema_version, indexed_documents, skipped_documents, scan_complete, warnings}`; falhas acrescentam `error` e `suggested_action`.
- `project status <slug> --json`: `{project, path, title, body}`. Em caso de erro, path/title/body ficam null e são acrescentadas as chaves `error` e `suggested_action`.
- `doctor --json`: `healthy`, `registry` (`path, state, exists, valid, instance_count, active_instance_id, entries, problems, error, suggested_action`) e `resolution` (`resolved, instance_path, instance_id, source, error, suggested_action`). Cada entrada do registro informa estado, erro e correção; caminhos antigos e UUID divergente são detectados.
- `version --json`: `{product_version, content_format_version, index_schema_version}`.
- `validate --json`: `{checked_files, errors, warnings, valid}`. Valores de segredo nunca aparecem nos diagnósticos.
- `instance list --json`: objeto validado do registro; em erro, `{registry, error, suggested_action}`.
- `instance current --json`: `{instance_id, path, source}`; em erro, as três chaves ficam null e são acrescentadas `error` e `suggested_action`.
- Se `validate --json` não resolver a instância ou não conseguir concluir a varredura, ainda emite `{checked_files, errors, warnings, valid}` com `valid: false`.

A saída humana é o padrão. Erros informam caminho e linha quando disponíveis, causa e correção sugerida. Nenhum comando faz commit/push, exclui dados ou sobrescreve notas silenciosamente.

## Escopo e limites da validação

O validador percorre Markdown gerenciado em `inbox/`, `projects/`, `reference/` e `archive/`. `README.md`, `AGENTS.md` da raiz e modelos editáveis não são notas gerenciadas. Valida frontmatter pelo schema Draft 2020-12 da Fase 0, tipo esperado para diretórios conhecidos, identidade do projeto, nomes, contenção de links relativos e caminhos internos reservados. Wikilinks Obsidian são rejeitados como sintaxe não canônica.

Links que não sejam Markdown precisam apontar para dentro de `attachments/`. Nomes de arquivos e diretórios de anexos devem usar ASCII minúsculo em kebab-case, com extensão minúscula. Symlinks que escapam ou estão quebrados são erros; symlinks internos não são percorridos. A ADR 0010 permite JPEG, PNG, GIF, WebP, PDF e texto puro UTF-8, limita cada anexo armazenado a 10 MiB e define aviso quando o total agregado ultrapassa 100 MiB. O validador inspeciona o conteúdo dos anexos por identificação baseada em assinaturas e heurísticas, rejeita payloads não permitidos e arquivos acima de 10 MiB, avisa quando a extensão diverge do conteúdo detectado e informa o total agregado acima de 100 MiB. Isso não equivale à validação estrutural completa de arquivos de imagem ou PDF. A importação aplica a mesma lista de formatos e o limite por arquivo aos candidatos, relata divergências de extensão e inclui o aviso agregado projetado. A exportação preserva byte a byte todos os arquivos regulares já armazenados em `attachments/`, inclusive os que o validador possa sinalizar, e informa o total agregado, com aviso acima de 100 MiB.

A detecção de segredo é heurística. Identifica atribuições comuns de credenciais, alguns prefixos de tokens e marcadores de chave privada. Os achados são avisos, salvo em modo estrito. O diagnóstico nunca imprime os bytes encontrados.

## Medições de qualidade e desempenho da busca

Execute a avaliação do corpus fictício versionado:

```sh
cargo test --lib search::tests::versioned_fictional_corpus_meets_recall_at_ten_target -- --nocapture
```

Execute o benchmark ignorado com 10 mil notas sintéticas:

```sh
ENGCRATE_BENCH_BIN="$PWD/target/release/engcrate" cargo test --test search_e2e manual_benchmark_search_with_ten_thousand_notes -- --ignored --nocapture
```

O benchmark cria 10 mil capturas Markdown fictícias, mede a geração do corpus e o comando inicial `engcrate index rebuild`, depois inicia nove processos reais do `engcrate search` em modo release usando `ENGCRATE_BENCH_BIN` e informa latência p50 e p95 de ponta a ponta. A medição inclui inicialização da CLI, resolução da instância, checagem do índice, varredura incremental dos arquivos e consulta FTS5. Ele registra as medições, sem inventar um limite de latência não aprovado. O relatório final da Fase 3 registra o resultado Release mais recente e o ambiente de medição; as execuções anteriores foram intencionalmente omitidas.

## Comportamento do índice derivado e decisão de dependência

- O único arquivo de índice é `.engcrate/index.sqlite`. É metadado gerado, ignorado pelo Git do template da instância e nunca contém a única cópia do conteúdo do usuário.
- Cada busca percorre os caminhos Markdown gerenciados, lê cada arquivo candidato legível e calcula uma impressão digital do conteúdo. Os metadados em cache são reaproveitados somente quando timestamp de modificação, tamanho em bytes e impressão digital coincidem; isso evita reanalisar o documento e atualizar desnecessariamente o índice, mas o arquivo ainda é lido para verificar se continua igual. Edições externas são detectadas mesmo quando preservam exatamente o timestamp e o tamanho em bytes. `index rebuild` força a reconstrução completa do índice; não é necessário para detectar essas edições. Documentos válidos novos ou alterados são inseridos ou atualizados incrementalmente; documentos apagados ou que se tornaram inválidos são removidos do índice. Edições manuais aparecem na busca seguinte.
- Índice regular ausente, corrompido ou incompatível é descartado e recriado automaticamente. Symlink ou objeto que não seja arquivo regular no caminho do índice é recusado, nunca seguido nem removido.
- `index rebuild` força a regeneração completa. Apagar `.engcrate/index.sqlite` é seguro: remove somente metadados derivados, não notas, anexos nem histórico Git. A próxima busca recria o índice.
- O tokenizer é SQLite FTS5 `unicode61 remove_diacritics 2`. Trata caixa e diacríticos comuns, mas não faz stemming nem morfologia específica de idioma. Os termos da consulta são tokens literais unidos por OR.
- O ranking usa BM25: título 8.0, corpo 1.0, tags 3.0 e projeto 2.0. O limite padrão é 10 e o máximo é 100.
- Decisão de dependências da candidata 1.0: `rusqlite = 0.41.0` com SQLite incorporada resolve `libsqlite3-sys 0.39.1`; o frontmatter YAML usa `serde-saphyr 3.2.0`; o MSRV declarado é Rust 1.89. `serde_yaml_ng` e `unsafe-libyaml` foram removidos. A escolha histórica da Fase 3 permanece registrada na [ADR 0007](../en/adr/0007-rusqlite-bundled.md); a escolha atual da candidata está na [ADR 0011](adr/0011-atualizacao-dependencias-1.0.md). A execução final de `cargo audit` feita pelo responsável carregou uma base com 1.691 advisories e examinou 130 dependências crate sem reportar advisory. O schema interno do índice está na versão 2; os metadados em cache evitam reanalisar e atualizar desnecessariamente o índice quando o conteúdo não muda, mas cada arquivo candidato legível continua sendo lido para calcular sua impressão digital em toda busca.

## Comando deliberadamente adiado

- `upgrade`: não existe comando de atualização ou migração de conteúdo. Nenhum formato futuro foi definido, portanto uma migração fictícia de v1 para v2 não será criada. Uma migração futura deverá cumprir os requisitos aprovados de dry-run, relatório/diff, backup, aplicação atômica, verificação e rollback antes da introdução do comando.
