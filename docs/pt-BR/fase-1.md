# Fase 1 — template e núcleo

Escopo desta entrega: template completo de instância, núcleo Rust para frontmatter/schemas/escrita atômica/slugs/links confinados, comandos de captura/projeto/decisão/validação/diagnóstico/instâncias, testes e CI multiplataforma.

## Comandos entregues

A sintaxe e o comportamento estão em comandos.md. A especificação normativa completa da Fase 0 continua em docs/en/ e sua lista de traduções pré-beta não é substituída por este resumo.

## Estrutura do template

O diretório instance-template/ é a fonte dos arquivos copiados por init:
- README.md e AGENTS.md.
- .gitignore ignora .obsidian/ e estado gerado em .engcrate/.
- inbox/, projects/, reference/maps/, archive/ e attachments/.
- Oito modelos Markdown em templates/, um para cada tipo oficial.

## Núcleo

- Parser YAML frontmatter com preservação do corpo Markdown.
- Validação JSON Schema Draft 2020-12 usando os três schemas aprovados na Fase 0.
- Escrita por arquivo temporário no mesmo diretório e persistência atômica.
- Slug kebab-case ASCII com dobra dos acentos portugueses mais comuns.
- Resolução de links relativos com normalização, canonicalização e bloqueio de saída da raiz, inclusive por symlink.
- Registry local conforme os caminhos por sistema operacional da Fase 0.

## Fora do escopo mantido

Busca/FTS5 de produto, MCP, importação, exportação, upgrade, embeddings, escrita por agente, sincronização própria, tarefas e telemetria.
