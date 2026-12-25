# ADR 0005: versões do produto, formato e índice são independentes

Estado: aceita. Data: 23/12/2026.

Contexto: binário, schema do conteúdo do usuário e índice descartável evoluem em ritmos diferentes.

Decisão: versionar o produto com SemVer, o formato do conteúdo separadamente e o schema interno do índice também separadamente.

Consequências: o índice pode ser reconstruído sem migrar notas. Migrações de formato exigem dry-run, diff, backup, aplicação atômica e rollback. Formatos futuros desconhecidos bloqueiam operações de escrita.
