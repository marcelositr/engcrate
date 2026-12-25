# Modelo de ameaças

Escopo: CLI, arquivos do vault, índice derivado, importação/exportação e MCP local via stdio.

## Ativos e fronteiras

Ativos: Markdown e anexos, contexto privado de projetos, raiz da instância, integridade do sistema de arquivos, índice SQLite e artefatos de release. Fronteiras: arquivos importados versus arquivos locais; CLI versus caminhos do sistema de arquivos; cliente MCP versus texto de notas retornado; arquivos do usuário versus estado gerado em .engcrate; código/dependências versus artefatos de CI.

## Ameaças e controles

- Prompt injection em notas: conteúdo é dado não confiável, nunca instrução ou autorização.
- Path traversal e escape por symlink: canonicalizar após resolução e impor contenção sob a raiz ativa.
- Leituras e varreduras MCP excessivas: impor limites de bytes, resultados e travessia. O validador atual de anexos não aplica allowlist de tipos de mídia nem limites de tamanho.
- Colisão na importação: relatório dry-run; nunca sobrescrever sem resolução explícita.
- Migração interrompida: backup, gravação atômica, verificação e rollback.
- Segredo em nota: avisar com caminho/linha/categoria; nunca imprimir o valor encontrado.
- Várias instâncias configuradas: vincular cada execução/processo MCP a exatamente uma raiz.
- Anexo malicioso: tratar o conteúdo como dado não confiável. O Engcrate não executa nem abre anexos automaticamente em prévia; o beta atual valida caminhos de armazenamento, nomes e limites de symlink, mas não aplica allowlist de tipos de mídia nem limite de tamanho.
- Índice corrompido: índice é derivado e reconstruível.

## Riscos residuais

Malware local, contas/sistema operacional comprometidos e processo local malicioso que substitua entradas do sistema de arquivos concorrentemente estão fora da fronteira de proteção. O MCP resolve caminhos canônicos e verifica contenção antes de abrir arquivos, mas a implementação portável com biblioteca padrão não consegue tornar essa verificação e abertura atômicas em todas as plataformas suportadas; um escritor local concorrente hostil pode explorar essa janela TOCTOU. O servidor foi projetado para rejeitar traversal estático e symlinks que escapem da raiz, não para isolar um processo hostil executado pelo mesmo usuário. A varredura MCP também termina com erro ao examinar 4.096 entradas do sistema de arquivos ou 32 níveis de diretório. Um cliente MCP autorizado pode exfiltrar conteúdo que tenha permissão para ler. A detecção de segredos é heurística. O usuário pode expor um vault ao enviá-lo para um remoto Git inadequado.

## Plano de verificação

Testes unitários para contenção de caminhos e limites; fixtures hostis para traversal, symlink e prompt injection; testes de colisão na importação e migração interrompida; testes do protocolo MCP que comprovem ausência de superfície de escrita; testes do scanner de segredos que comprovem que os bytes encontrados nunca aparecem na saída.
