# Relatório da Fase 0

Estado: aprovada na auditoria do Muçarelo e integrada à main. O PR #1 foi integrado por merge commit em 23/12/2026: 5eeda7e90ab9d2bdd2605f3539cccdf96ce7cbed. Os schemas atualizados, a fixture do registro, o validador e o spike FTS5 descartável passaram na matriz Linux/macOS/Windows da execução #23. O spike permanece em fts5-spike/ como evidência de viabilidade explicitamente descartável; não é código de produto e não será reutilizado pelo núcleo da Fase 1.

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
A matriz atualizada passou nos três sistemas na [execução #23](https://github.com/marcelositr/engcrate/actions/runs/51395675021), commit `e1254b2e166333c4f82a8f12470cdadbc4a86b0c`.

Saída do validador em Linux, macOS e Windows:
```text
Validated 8 Markdown fixtures against schemas/document.schema.json
Validated instance metadata against schemas/instance.schema.json
Validated local instance registry against schemas/registry.schema.json
Resolved 2 relative Markdown links inside the fixture root
```

O smoke confirmou FTS5, busca sem acento em português e busca em inglês. Teste Rust em cada plataforma: `1 passed; 0 failed`. Formatação Rust também passou. A execução #23 valida especificamente o novo schema do registro, a fixture de múltiplas instâncias e as verificações do validador.

Artefatos:
- [Linux](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17687904464)
- [macOS](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688602318)
- [Windows](https://github.com/marcelositr/engcrate/actions/runs/51395675021/artifacts/17688453406)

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
Código do produto, CLI, servidor MCP, importador/exportador, IA, telemetria, tarefas, colaboração e qualquer dado pessoal/de cliente. O spike continua identificado como descartável após a aceitação da viabilidade. Não deve ser tratado como código de produto nem incorporado ao núcleo; sua remoção pode ser feita como limpeza isolada. Não fazer merge sem auditoria e autorização explícita.
