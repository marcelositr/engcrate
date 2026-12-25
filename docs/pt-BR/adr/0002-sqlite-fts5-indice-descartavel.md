# ADR 0002: SQLite FTS5 é um índice descartável

Estado: aceita, condicionada ao spike de viabilidade da Fase 0. Data: 23/12/2026.

Contexto: a busca deve ser rápida, local, suficientemente bilíngue para português e inglês e independente de serviços externos.

Decisão: usar SQLite FTS5 como índice derivado sobre texto Markdown e tags. Nunca armazenar o conteúdo canônico do usuário somente em SQLite. Não usar embeddings nem busca vetorial.

Consequências: reconstruir o índice deve ser obrigatório e seguro. O código do produto precisa lidar com índices obsoletos/corrompidos e versionamento de schema. A binding Rust e o FTS5 precisavam passar pelo spike Linux/macOS/Windows antes da implementação do produto.
