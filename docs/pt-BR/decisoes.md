# Decisões arquiteturais (equivalente em português)

- ADR 0001: Markdown é a fonte canônica; Git é sincronização/histórico, com commit e push manuais.
- ADR 0002: SQLite FTS5 é índice derivado e descartável; o conteúdo não depende exclusivamente do banco.
- ADR 0003: MCP 1.0 é local, via stdio e somente leitura; sem HTTP, shell ou escrita.
- ADR 0004: Obsidian é opcional. Markdown comum e links relativos são o formato portátil.
- ADR 0005: versões do produto, formato e índice são independentes.
- ADR 0006: várias instâncias são permitidas, mas cada execução usa exatamente uma.

- ADR 0007: rusqlite 0.40.2 com SQLite incorporada para FTS5, mantendo MSRV Rust 1.88; licença MIT/domínio público; custos de build/binário e prova Linux medidos antes da auditoria final.
- ADR 0008: beta privado somente Linux; Windows/macOS continuam como alvos internos de longo prazo, com código portável obrigatório e prova multiplataforma adiada até depois do uso real aprovado e da decisão futura de abertura pública.
