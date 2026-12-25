# ADR 0003: MCP local via stdio e somente leitura na 1.0

Estado: aceita. Data: 23/12/2026.

Contexto: clientes de IA precisam de contexto, mas o servidor de contexto não deve ganhar autoridade silenciosa sobre um vault.

Decisão: MCP local via stdio, com ferramentas de leitura limitadas. Sem listener HTTP, ferramentas de escrita/exclusão, execução de shell ou acesso arbitrário ao sistema de arquivos na 1.0.

Consequências: a inicialização pelo cliente é explícita. Confinamento à raiz, verificações de symlink, limites de tamanho e marcação de conteúdo não confiável são obrigatórios.
