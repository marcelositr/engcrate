# Relatório da Fase 2 — CLI completa sem índice de busca

**Estado: IMPLEMENTAÇÃO CONCLUÍDA; PROVA LOCAL NO LINUX PENDENTE; AINDA NÃO PRONTA PARA AUDITORIA FINAL.**

Branch: `phase-2-cli-complete`. Este relatório registra o baseline da implementação. Nenhum workflow do GitHub Actions foi executado. Marcelo precisa rodar os testes localmente no Linux e apresentar a saída real antes de a Fase 2 ser considerada pronta para a auditoria final do Muçarelo.

## Escopo implementado

- Comandos adicionados: `today`, `project status`, `note new`, `doctor` ampliado e `version`.
- Leituras feitas diretamente dos arquivos; `today` não cria nem consulta índice.
- Saída humana e contratos `--json` estáveis para comandos de leitura e validação, inclusive envelopes JSON parseáveis quando a resolução ou leitura falha.
- Validação ampliada para estrutura de caminhos, nomes, tipos de documentos, campos obrigatórios, identidade do projeto, links relativos, localização de anexos, caminhos reservados e heurísticas de segredo.
- Diagnósticos de segredo informam somente caminho, linha e categoria. O valor encontrado nunca é impresso.
- Cobertura escrita de testes unitários, golden, fixtures válidas/inválidas e E2E da CLI, incluindo traversal e symlinks hostis.
- Documentação de comandos atualizada em inglês e português brasileiro.

## Comportamento dos novos comandos

- `today [--json]`: lê todas as capturas válidas em `inbox/`, da mais recente para a mais antiga (caminho é desempate determinístico), e os projetos válidos em `projects/`. Para este comando, projeto ativo é um diretório que contém `state.md` regular, válido pelo schema, cujo campo `project` corresponde ao slug do diretório. Projetos movidos para `archive/` não entram. Nenhum limite arbitrário de resultados foi inventado.
- `project status <slug> [--json]`: lê e apresenta o `state.md`, confere identidade do projeto e schema, sem modificá-lo.
- `note new <projeto> <slug>`: lê o corpo Markdown de stdin ou do editor configurado em `VISUAL`/`EDITOR`; a primeira linha não vazia vira título, o slug vira o nome do arquivo e o frontmatter é gerado automaticamente. Nota existente nunca é sobrescrita.
- `doctor [--json]`: informa caminho/estado/validade do registry, saúde de cada entrada registrada, caminhos antigos e UUID divergente do marcador; explica a fonte usada para resolver a instância da execução; confere as pastas obrigatórias da raiz e sugere correções.
- `version [--json]`: informa versão do produto, do formato de conteúdo e do schema do índice. A versão do schema do índice é JSON `null`, pois o índice de produto pertence à Fase 3.

## Comportamento da validação

O validador confere:
- schema frontmatter Draft 2020-12, campos obrigatórios e tipos oficiais;
- tipo esperado para diretórios conhecidos e consistência do campo `project` com a localização;
- nomes de documentos, projetos, diretórios de archive e anexos em ASCII minúsculo kebab-case;
- estrutura permitida em `inbox/`, `projects/`, `reference/` e `archive/`;
- caminhos internos reservados e wikilinks Obsidian como sintaxe não canônica;
- contenção de links relativos e links para anexos armazenados em `attachments/`;
- nomes de arquivos/diretórios de anexos, contenção de symlinks e links simbólicos quebrados ou que escapam da raiz;
- atribuições heurísticas de credenciais, prefixos conhecidos de tokens e marcadores de chave privada.

Destinos relativos ausentes e possíveis segredos são avisos por padrão; `--strict` promove avisos a erros. Diagnósticos são ordenados para saída humana/JSON determinística. Valores de segredo são omitidos.

### Política de anexos não inventada

A especificação da Fase 0 exige ADR antes de escolher allowlist de tipos e tamanho máximo dos anexos. Portanto, a Fase 2 garante armazenamento sob `attachments/`, nomes portáveis e contenção de symlinks, mas **não** inventa allowlist de extensões nem limite de tamanho. Essa decisão permanece explícita para antes do beta.

## Arquivos criados ou alterados

- `src/main.rs`: novos comandos, saída estável e erros JSON, diagnóstico completo e resolução segura de diretórios de projeto.
- `src/lib.rs`: validação de caminhos/tipos, caminhos reservados, varredura de anexos, symlinks e detecção de segredo sem revelar valor.
- `tests/cli_e2e.rs`: cobertura dos comandos novos, saída humana/JSON, avisos e modo estrito, registry ausente/corrompido/desatualizado, state ausente, mais de dez capturas, traversal e symlinks hostis.
- `tests/golden.rs`: golden de project-note e fixtures de schema para project-note.
- `tests/golden/project-note.md`.
- `tests/fixtures/valid/project-note.md`.
- `tests/fixtures/invalid/project-note-missing-project.md`.
- `docs/en/commands.md`.
- `docs/pt-BR/comandos.md`.
- `docs/en/phase-2-report.md`.
- `docs/pt-BR/fase-2.md`.

`Cargo.toml` não mudou. Nenhuma dependência nova foi adicionada. `tempfile` continua em dependências de produção porque a captura com editor configurado usa arquivo temporário; revisar antes do beta se essa dependência deve continuar em produção ou ficar dividida com dev-dependency, além do peso de `jsonschema`, conforme observação da auditoria da Fase 1.

## Inventário e estado dos testes

A branch contém os seguintes testes escritos para execução no Linux:

- 13 testes unitários em `src/lib.rs`;
- 17 testes E2E da CLI em `tests/cli_e2e.rs`;
- 4 testes golden/fixtures em `tests/golden.rs`;
- total esperado no Linux: **34 testes**.

**Saída real dos testes da Fase 2: ainda não disponível.** O ambiente usado para editar a branch pelo GitHub não possui `rustc`, `cargo` nem `rustfmt`. A contagem acima é inventário dos testes escritos, não afirmação de que passaram. Nenhuma CI foi disparada. Windows/macOS continuam adiados até uma única matriz completa antes do beta, mediante pedido explícito.

## Como testar localmente no Linux

Em checkout limpo de `phase-2-cli-complete`, com Rust 1.88 ou superior:

```sh
cargo fmt --all
cargo fmt --all -- --check
cargo build --release
cargo install --path . --root target/phase-2-install --force
ENGCRATE_TEST_INSTALLED_BIN="$PWD/target/phase-2-install/bin/engcrate" cargo test --all-targets -- --nocapture
"$PWD/target/phase-2-install/bin/engcrate" --help
```

Depois, faça o fluxo de aceitação somente pelo terminal, em diretório descartável:

```sh
SMOKE_ROOT="$(mktemp -d)"
BIN="$PWD/target/phase-2-install/bin/engcrate"
"$BIN" init "$SMOKE_ROOT/instance"
cd "$SMOKE_ROOT/instance"
printf 'Captura fictícia para smoke test\n' | "$BIN" capture
"$BIN" project new orbit-ledger
printf 'Nota fictícia de projeto\nSegunda linha\n' | "$BIN" note new orbit-ledger smoke-note
"$BIN" today
"$BIN" project status orbit-ledger
"$BIN" doctor
"$BIN" version
"$BIN" validate
```

Não faça commit nem push dos artefatos locais. Em particular, `Cargo.lock` gerado localmente não passa a fazer parte desta branch sem aprovação separada.

## Critérios de aceite

- [x] `today` lê capturas e estado dos projetos diretamente do Markdown, sem índice; E2E cobre 12 capturas.
- [x] `project status` lê state.md e o E2E verifica que o arquivo não foi alterado.
- [x] `note new` cria frontmatter project-note, deriva o título da primeira linha não vazia e recusa sobrescrita.
- [x] `doctor` informa origem da resolução, estado do registry, entradas ausentes/corrompidas/desatualizadas e problemas nas pastas obrigatórias, com correções sugeridas.
- [x] `version` informa produto, formato e versão de schema de índice ainda inexistente.
- [x] Comandos de leitura/validação têm contratos humanos e JSON estáveis documentados, inclusive envelopes de erro.
- [x] Validação cobre schemas, campos obrigatórios, tipo/localização, nomes, links relativos, anexos, caminhos reservados, traversal e symlinks que escapam; valores de segredo são omitidos.
- [x] Testes hostis escritos para traversal e symlinks externos nas raízes de conteúdo, diretórios de projeto, subdiretórios de projeto e anexos.
- [x] Documentação em inglês e pt-BR atualizada.
- [ ] Formatação, build, instalação, os 34 testes e smoke no Linux executados pelo usuário: **pendente**.
- [ ] Auditoria final do Muçarelo na Fase 2: pendente após a prova Linux.
- [adiado] Windows/macOS: uma única matriz completa antes do beta, mediante pedido explícito do responsável. O adiamento não equivale a aprovação nessas plataformas.

## Decisões e riscos

- Interpretação de projeto ativo em `today`: filho direto de `projects/` com `state.md` regular, válido pelo schema e correspondente ao slug do diretório. A árvore separada `archive/` fica de fora. Isso segue o layout aprovado e a regra de que `state.md` é o estado autoritativo do projeto.
- `today` lista todas as capturas em ordem determinística da mais recente para a mais antiga; não introduz limite de resultados que não está no contrato.
- Nenhuma allowlist ou limite de tamanho para anexos foi escolhido porque a Fase 0 exige ADR antes de definir padrões.
- A varredura de segredo é heurística: pode gerar falsos positivos e não reconhecer todos os formatos. É auxílio de alerta, não um gerenciador de segredos.
- O parser de links cobre links inline e referências comuns do projeto, não todo o CommonMark.
- Execução multiplataforma ainda não comprovada. Os caminhos usam APIs da biblioteca padrão; separadores Markdown com barra invertida são recusados como não portáveis; symlinks são testados no Linux e voltam a ser conferidos na matriz pré-beta.
- Nenhuma dependência nova foi adicionada. Revisar `tempfile` em produção e peso/recursos de `jsonschema` antes do beta.
- A observação da Fase 1 sobre dependências continua não bloqueadora; não foi feita troca de `tempfile` nem substituição de `jsonschema` nesta fase.

## Fora do escopo

Busca/índice FTS5, MCP, importação/exportação, upgrade, embeddings, escrita por agente, sincronização própria, gerenciador de tarefas, telemetria e qualquer recurso não listado. A Fase 3 não começou.

Os dois workflows do GitHub Actions continuam exclusivamente manuais (`workflow_dispatch`). Nenhum gatilho automático foi reintroduzido e nenhum workflow foi disparado.
