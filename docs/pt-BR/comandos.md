# Comandos implementados nas Fases 1 e 2

Este documento cobre os comandos já implementados. Não é tradução integral do contrato futuro da CLI 1.0. Busca/índice pertencem à Fase 3; MCP pertence à Fase 4.

## Comandos

- `init [CAMINHO]`: inicializa uma instância vazia, cria `.engcrate/instance.json`, a estrutura e os oito modelos, e registra a instância. Recusa diretório não vazio e não altera silenciosamente a seleção padrão.
- `capture [TEXTO]`: captura somente o corpo Markdown em `inbox/`. Sem TEXTO, lê stdin ou abre o editor configurado (`VISUAL`, depois `EDITOR`). Gera frontmatter, UUID, datas UTC RFC3339, título da primeira linha não vazia e nome automaticamente. Não pergunta classificação.
- `today [--json]`: lê a instância ativa sem índice. Mostra todas as capturas válidas em `inbox/`, ordenadas por `created_at` decrescente, e os projetos ativos em `projects/`. Para este comando, projeto ativo é aquele que possui um arquivo regular `state.md` no seu diretório. Não modifica arquivos.
- `instance register <CAMINHO> [--label RÓTULO]`: confere o marcador de uma instância existente e a registra.
- `instance list [--json]`: lista instâncias registradas e identifica a seleção padrão.
- `instance use <UUID>`: define a instância padrão.
- `instance current [--json]`: mostra a instância resolvida nesta execução.
- `project new <slug>`: cria `projects/<slug>/state.md` e as pastas `decisions/` e `notes/`.
- `project status <slug> [--json]`: lê e apresenta `projects/<slug>/state.md`, sem editar.
- `decision new <projeto> <slug>`: cria uma decisão proposta na pasta `decisions/` de um projeto existente.
- `note new <projeto> <slug>`: cria uma nota `project-note` em `notes/`. O corpo Markdown vem de stdin ou do editor configurado por `VISUAL` / `EDITOR`. A primeira linha não vazia vira título; o slug vira nome do arquivo. Não sobrescreve uma nota existente.
- `validate [--strict] [--json]`: valida schemas dos documentos, campos obrigatórios, consistência entre tipo e diretório, nomes kebab-case, links relativos, caminhos reservados, localização/nomes de anexos e padrões heurísticos de segredo. Achados de segredo informam somente caminho, linha e categoria, nunca o valor. Destinos relativos ausentes e possíveis segredos são avisos; `--strict` promove avisos a erros. Não grava na instância.
- `doctor [--json]`: informa caminho, estado e validade do registro, quantidade de instâncias, UUID padrão e explica qual instância foi selecionada e por qual origem. Problemas incluem causa e correção sugerida.
- `version [--json]`: informa versão do produto, versão do formato de conteúdo e versão do schema do índice. Até a Fase 3 criar o índice de produto, `index_schema_version` é JSON `null`.

Qualquer comando pode receber `--instance <CAMINHO|UUID>` antes do comando. Essa opção substitui `ENGCRATE_INSTANCE`, a descoberta pelo diretório ancestral e o padrão do registro. Seleção explícita ou variável de ambiente inválida falha sem fallback silencioso.

## Contratos JSON estáveis

As chaves abaixo são campos estáveis da saída de cada comando:

- `today --json`: `{captures, active_projects, warnings}`. Capturas usam `{path, title, created_at}` (mais recente primeiro, sem limite artificial de quantidade); projetos usam `{slug, path, title, body}` (ordenados por slug). Se a instância não resolver ou a leitura falhar, os arrays continuam presentes e são acrescentadas `error` e `suggested_action`.
- `project status <slug> --json`: `{project, path, title, body}`. Em caso de erro, path/title/body ficam null e são acrescentadas as chaves `error` e `suggested_action`.
- `doctor --json`: `healthy`, `registry` (`path, state, exists, valid, instance_count, active_instance_id, entries, problems, error, suggested_action`) e `resolution` (`resolved, instance_path, instance_id, source, error, suggested_action`). Cada entrada do registro informa estado, erro e correção; caminhos antigos e UUID divergente são detectados. Registro ausente ou inválido também deixa `healthy: false`, com sugestão de `instance register` quando aplicável. A seção `resolution` inclui `layout_valid` e `layout_problems`, verificando as pastas reais `inbox/`, `projects/`, `reference/`, `archive/`, `attachments/`, `templates/` e `.engcrate/`, sem varrer o conteúdo das notas.
- `version --json`: `{product_version, content_format_version, index_schema_version}`.
- `validate --json`: `{checked_files, errors, warnings, valid}`. Valores de segredo nunca aparecem nos diagnósticos.
- `instance list --json`: objeto validado do registro; em erro, `{registry, error, suggested_action}`.
- `instance current --json`: `{instance_id, path, source}`; em erro, as três chaves ficam null e são acrescentadas `error` e `suggested_action`.
- Se `validate --json` não resolver a instância ou não conseguir concluir a varredura, ainda emite `{checked_files, errors, warnings, valid}` com `valid: false`.

A saída humana é o padrão. Erros informam caminho e linha quando disponíveis, causa e correção sugerida. Nenhum comando faz commit/push, exclui dados ou sobrescreve notas silenciosamente.

## Escopo e limites da validação

O validador percorre Markdown gerenciado em `inbox/`, `projects/`, `reference/` e `archive/`. `README.md`, `AGENTS.md` da raiz e modelos editáveis não são notas gerenciadas. Valida frontmatter pelo schema Draft 2020-12 da Fase 0, tipo esperado para diretórios conhecidos, identidade do projeto, nomes, contenção de links relativos e caminhos internos reservados. Wikilinks Obsidian são rejeitados como sintaxe não canônica.

Links que não sejam Markdown precisam apontar para dentro de `attachments/`. Nomes de arquivos e diretórios de anexos devem usar ASCII minúsculo em kebab-case, com extensão minúscula. Symlinks que escapam ou estão quebrados são erros; symlinks internos não são percorridos. O contrato da Fase 0 exige ADR antes de definir allowlist de tipos e tamanho máximo de anexos. A Fase 2 não inventa allowlist nem limite; essa decisão continua explícita para antes do beta.

A detecção de segredo é heurística. Identifica atribuições comuns de credenciais, alguns prefixos de tokens e marcadores de chave privada. Os achados são avisos, salvo em modo estrito. O diagnóstico nunca imprime os bytes encontrados.

## Comandos previstos para fases posteriores

- `search <consulta>` e `index rebuild`: Fase 3.
- `mcp`: Fase 4.
- `import`, `export` e `upgrade`: fases posteriores, fora da Fase 2.
