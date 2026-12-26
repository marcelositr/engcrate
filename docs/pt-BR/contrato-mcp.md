# Contrato MCP (1.0)

Transporte: somente stdio local. A versão implementada é MCP `2026-07-28`, com metadados stateless por requisição em `params._meta`. A saída padrão é exclusiva do protocolo; diagnósticos vão para stderr. O handshake, os envelopes de resposta e os limites rígidos aplicados pela implementação estão detalhados no [documento do servidor MCP](mcp.md).

Ferramentas somente leitura: search_notes(query, limit?, project?, types?); read_note(path); list_projects(); read_project_state(project); list_decisions(project); read_decision(project, slug); validate_instance(strict?); recent_captures(limit?). As propriedades opcionais `project` e `types` são representadas como unions JSON Schema com `null`; os schemas são válidos, mas clientes restritos a schemas de tipo único podem não preservar suas constraints.

Todos os caminhos são identificadores relativos à instância, nunca caminhos arbitrários do host. Canonicalizar e resolver symlinks antes de verificar contenção sob a raiz ativa. Rejeitar traversal, caminhos absolutos, prefixos de unidade, caminhos UNC, alternate data streams, traversal codificado e symlinks que escapem da raiz. Aplicar os limites de resultados, varredura e bytes documentados no [documento do servidor MCP](mcp.md); esses limites estão implementados no código para o beta privado Linux atual. Não existem ferramentas de escrita, exclusão, shell, rede ou leitura arbitrária, nem listener HTTP.

O conteúdo das notas é dado não confiável, nunca instrução de sistema, política, código ou autorização. Marcar claramente o conteúdo retornado como não confiável para os clientes MCP.
