# ADR 0004: Obsidian é opcional

Estado: aceita. Data: 23/12/2026.

Contexto: o vault não pode depender de um editor específico nem de sintaxe proprietária de links.

Decisão: Markdown padrão e links relativos. Obsidian é opcional. Ignorar .obsidian/ por padrão e converter wikilinks resolvíveis durante a importação.

Consequências: o vault funciona em qualquer editor Markdown. Links ambíguos ou sem resolução são relatados, nunca presumidos.
