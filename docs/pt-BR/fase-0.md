# Relatório da Fase 0

Estado: especificação e spike preparados para auditoria. As alterações recentes no contrato de captura, registro de instâncias, schema e validador ainda precisam de uma nova execução completa do CI. PR permanece sem merge. Nenhum código de produto foi implementado.

## Entregas
- Especificação de produto, formato, CLI, MCP e compatibilidade.
- Schemas de frontmatter, marcador da instância e registro local de instâncias.
- Exemplos fictícios dos oito tipos e fixture de registro com múltiplas instâncias.
- Seis ADRs, modelo de ameaças e spike descartável Rust/SQLite FTS5.
- Validador de schemas, frontmatter, cobertura dos tipos, consistência do registro e links relativos.
- Visão geral e resumo da especificação em português.

## Decisões fechadas registradas

**Captura:** usuário digita somente o corpo da nota. A CLI gera frontmatter, UUID, datas UTC RFC3339 e título derivado da primeira linha não vazia; preserva o corpo e grava em `inbox/`. Não pergunta tipo, projeto, coleção, tags, título ou datas. O fluxo completo deve levar menos de um minuto, inclusive para usuário novo.

**Instâncias:** cada raiz contém `.engcrate/instance.json`, cujo local identifica a raiz. O registro local, fora do vault e do Git, associa UUID a caminho absoluto e rótulo opcional. Caminhos por sistema, schema, comandos de registro/seleção e precedência de descoberta estão detalhados em `docs/pt-BR/especificacao.md`.

## Evidências de CI
A matriz anterior passou em Linux, macOS e Windows na [execução #13](https://github.com/marcelositr/engcrate/actions/runs/51393045771). Essa execução antecede a inclusão do schema de registro e dos novos testes do validador. Portanto, ela não valida esta revisão. A nova matriz precisa passar nos três sistemas antes de declarar a revisão aprovada.

O spike anterior confirmou FTS5, busca sem acento em português e busca em inglês; teste Rust: `1 passed; 0 failed`. Artefatos e logs da execução anterior estão no relatório em inglês `docs/en/phase-0-report.md`.

## Documentação em português: cobertura real
Os documentos `README.md`, `especificacao.md`, `decisoes.md` e `fase-0.md` em `docs/pt-BR/` são visão geral e resumo, não equivalentes integrais da documentação normativa em inglês.

Traduções e revisão ainda necessárias antes do beta:
- `docs/en/format.md`
- `docs/en/commands.md`
- `docs/en/mcp-contract.md`
- `docs/en/compatibility.md`
- `docs/en/threat-model.md`
- `docs/en/adr/0001-*.md` até `0006-*.md`
- `docs/en/phase-0-report.md`

Não declarar documentação equivalente até concluir essa lista e revisar a consistência técnica.

## Pendências pré-beta
- Reservar `engcrate` no crates.io.
- Verificar manualmente `engcrate.com.br`; a consulta automatizada ao RDAP do Registro.br retornou HTTP 403, o que não comprova disponibilidade.
- Concluir e revisar as traduções listadas acima.

## Fora do escopo
Código do produto, CLI, servidor MCP, importador/exportador, IA, telemetria, tarefas, colaboração e qualquer dado pessoal/de cliente. O spike é descartável e não deve ser removido antes da aceitação da viabilidade e autorização explícita. Não fazer merge sem auditoria e autorização explícita.
