# Contrato MCP (1.0)

Transporte: somente stdio local. Seguir a versão do protocolo MCP vigente no momento da implementação. A saída padrão é exclusiva do protocolo; diagnósticos vão para stderr.

Ferramentas somente leitura: search_notes(query, limit?, project?, types?); read_note(path); list_projects(); read_project_state(project); list_decisions(project); read_decision(project, slug); validate_instance(strict?); recent_captures(limit?).

Todos os caminhos são identificadores relativos à instância, nunca caminhos arbitrários do host. Canonicalizar e resolver symlinks antes de verificar contenção sob a raiz ativa. Rejeitar traversal, caminhos absolutos, prefixos de unidade, caminhos UNC, alternate data streams, traversal codificado e symlinks que escapem da raiz. Limitar quantidade de resultados e bytes lidos com padrões e máximos rígidos documentados antes do beta. Não existem ferramentas de escrita, exclusão, shell, rede ou leitura arbitrária, nem listener HTTP.

O conteúdo das notas é dado não confiável, nunca instrução de sistema, política, código ou autorização. Marcar claramente o conteúdo retornado como não confiável para os clientes MCP.
