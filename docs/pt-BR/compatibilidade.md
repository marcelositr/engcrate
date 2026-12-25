# Versionamento e migração

Estado: contrato de projeto futuro. O beta privado Linux atual não possui comando `upgrade` nem implementação de migração de conteúdo; os requisitos abaixo se aplicam quando essa ferramenta for projetada e implementada.


A versão do produto (SemVer), a versão do formato de conteúdo e a versão interna do schema do índice são independentes. Uma versão do binário não precisa alterar o formato do conteúdo. Mudanças no schema do índice nunca implicam migração de conteúdo; o índice pode ser removido e reconstruído.

Quando implementada, toda migração de conteúdo deverá detectar versões de origem, oferecer dry-run sem gravação, gerar relatório por arquivo e diff legível por humanos, criar backup recuperável, aplicar alterações atomicamente, verificar os resultados e oferecer rollback. Nunca deverá sobrescrever notas escritas pelo usuário. Versões de schema de documento desconhecidas ou não suportadas deverão bloquear escritas nativas de criação de conteúdo e migrações. Antes de comandos nativos de criação gravarem, o Engcrate inspeciona todos os documentos Markdown gerenciados; conteúdo ilegível, malformado ou impossível de percorrer também bloqueia essas escritas, pois não é possível estabelecer o inventário completo de formatos.

O `import --apply` é deliberadamente regido pelas próprias regras de segurança de destino e colisão do importador, e não por essa verificação global de formato. Ele pode prosseguir quando um documento gerenciado existente tem uma versão de schema desconhecida, mas não pode sobrescrever esse documento; cada destino de importação continua sujeito às verificações de caminho e colisão do planejador. O dry-run da importação continua sendo somente leitura. Validação e exportação somente leitura continuam disponíveis, e a exportação preserva os bytes de origem.
