# ADR 0006: uma instância ativa por execução

Estado: aceita. Data: 23/12/2026.

Contexto: vaults pessoais, de trabalho e de laboratório devem permanecer separados para evitar mistura acidental.

Decisão: várias instâncias são permitidas, mas cada execução resolve exatamente uma instância ativa. Nunca consultar várias em conjunto.

Consequências: a seleção da instância é explícita, documentada e visível na saída de doctor. O MCP fica vinculado a uma raiz durante toda sua vida.
