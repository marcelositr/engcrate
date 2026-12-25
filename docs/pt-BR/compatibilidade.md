# Versionamento e migração

A versão do produto (SemVer), a versão do formato de conteúdo e a versão interna do schema do índice são independentes. Uma versão do binário não precisa alterar o formato do conteúdo. Mudanças no schema do índice nunca implicam migração de conteúdo; o índice pode ser removido e reconstruído.

Toda migração de conteúdo detecta versões, oferece dry-run sem gravação, gera relatório por arquivo e diff legível por humanos, cria backup recuperável, aplica alterações atomicamente, verifica os resultados e oferece rollback. Nunca sobrescreve notas escritas pelo usuário. Formatos futuros desconhecidos bloqueiam escrita e migração; uma exportação somente leitura deve preservar os bytes de origem sempre que possível.
