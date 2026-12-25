# Modelo de ameaças

Escopo: CLI atual, arquivos do vault, índice derivado e MCP local via stdio. Importação/exportação e migração de conteúdo estão planejadas, mas não foram implementadas no beta atual; seus cenários de ameaça e controles são requisitos de projeto futuro.

## Ativos e fronteiras

Ativos: Markdown e anexos, contexto privado de projetos, raiz da instância, integridade do sistema de arquivos, índice SQLite e artefatos de release. Fronteiras: Markdown fornecido pelo usuário versus estado gerado em .engcrate; CLI versus caminhos do sistema de arquivos; cliente MCP versus texto de notas retornado; código/dependências versus artefatos de CI.

## Ameaças e controles

- Prompt injection em notas: conteúdo é dado não confiável, nunca instrução ou autorização.
- Path traversal e escape por symlink: canonicalizar após resolução e impor contenção sob a raiz ativa.
- Leituras e varreduras MCP excessivas: impor limites de bytes, resultados e travessia. O validador atual de anexos não aplica allowlist de tipos de mídia nem limites de tamanho.
- Segredo em nota: avisar com caminho/linha/categoria; nunca imprimir o valor encontrado.
- Várias instâncias configuradas: vincular cada execução/processo MCP a exatamente uma raiz.
- Anexo malicioso: tratar o conteúdo como dado não confiável. O Engcrate não executa nem abre anexos automaticamente em prévia; o beta atual valida caminhos de armazenamento, nomes e limites de symlink, mas não aplica allowlist de tipos de mídia nem limite de tamanho.
- Índice corrompido: índice é derivado e reconstruível.

## Riscos residuais

Malware local, contas/sistema operacional comprometidos e processo local malicioso que substitua entradas do sistema de arquivos concorrentemente estão fora da fronteira de proteção. O MCP resolve caminhos canônicos e verifica contenção antes de abrir arquivos, mas a implementação portável com biblioteca padrão não consegue tornar essa verificação e abertura atômicas em todas as plataformas suportadas; um escritor local concorrente hostil pode explorar essa janela TOCTOU. O servidor foi projetado para rejeitar traversal estático e symlinks que escapem da raiz, não para isolar um processo hostil executado pelo mesmo usuário. A varredura MCP também termina com erro ao examinar 4.096 entradas do sistema de arquivos ou 32 níveis de diretório. Um cliente MCP autorizado pode exfiltrar conteúdo que tenha permissão para ler. A detecção de segredos é heurística. O usuário pode expor um vault ao enviá-lo para um remoto Git inadequado.

## Verificação atual

Testes unitários cobrem contenção de caminhos e limites; fixtures hostis cobrem traversal, symlink e prompt injection; testes do protocolo MCP comprovam ausência de superfície de escrita; testes do scanner de segredos comprovam que os bytes encontrados nunca aparecem na saída.

## Verificação futura de importação/migração

Quando importação e migração forem implementadas, deverão ser adicionados testes para colisões na importação e migrações interrompidas. Esses testes não fazem parte do beta atual porque essas funcionalidades ainda não existem.
