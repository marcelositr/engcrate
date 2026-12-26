# Modelo de ameaças

Escopo: CLI atual, arquivos do vault, índice derivado, MCP local via stdio e implementação de importação/exportação da Fase 6 na branch `phase-6-1.0`. Migração/upgrade de conteúdo continua como trabalho futuro. A importação usa origem não confiável, inventário sem seguir symlinks, detecção de anexos pelo conteúdo, dry-run padrão, recusa de colisões e journal para rollback controlado.

## Ativos e fronteiras

Ativos: Markdown e anexos, contexto privado de projetos, raiz da instância, integridade do sistema de arquivos, índice SQLite e artefatos de release. Fronteiras: Markdown fornecido pelo usuário versus estado gerado em .engcrate; CLI versus caminhos do sistema de arquivos; cliente MCP versus texto de notas retornado; código/dependências versus artefatos de CI.

## Ameaças e controles

- Prompt injection em notas: conteúdo é dado não confiável, nunca instrução ou autorização.
- Path traversal e escape por symlink: canonicalizar após resolução e impor contenção sob a raiz ativa.
- Leituras e varreduras MCP excessivas: impor limites de bytes, resultados e travessia.
- Segredo em nota: avisar com caminho/linha/categoria; nunca imprimir o valor encontrado.
- Várias instâncias configuradas: vincular cada execução/processo MCP a exatamente uma raiz.
- Anexo malicioso: tratar o conteúdo como dado não confiável. O Engcrate não executa nem abre anexos automaticamente em prévia. O validador e o importador da Fase 6 aplicam a allowlist aprovada de JPEG, PNG, GIF, WebP, PDF e texto puro UTF-8, limite de 10 MiB por arquivo, restrições de caminho/symlink e aviso para total agregado acima de 100 MiB. A identificação é baseada em assinaturas e heurísticas, não em validação estrutural completa. A exportação preserva byte a byte todos os anexos regulares armazenados, inclusive os que o validador possa sinalizar.
- Índice corrompido: índice é derivado e reconstruível.

## Riscos residuais

Malware local, contas/sistema operacional comprometidos e processo local malicioso que substitua entradas do sistema de arquivos concorrentemente estão fora da fronteira de proteção. O MCP resolve caminhos canônicos e verifica contenção antes de abrir arquivos, mas a implementação portável com biblioteca padrão não consegue tornar essa verificação e abertura atômicas em todas as plataformas suportadas; um escritor local concorrente hostil pode explorar essa janela TOCTOU. O servidor foi projetado para rejeitar traversal estático e symlinks que escapem da raiz, não para isolar um processo hostil executado pelo mesmo usuário. A varredura MCP também termina com erro ao examinar 4.096 entradas do sistema de arquivos ou 32 níveis de diretório.

A exportação abre arquivos de origem sem seguir symlinks e, em Unix, percorre diretórios usando descritores retidos. Compara metadados da origem antes e depois de cada cópia e rejeita alterações detectadas antes de publicar a árvore preparada. Isso é detecção de mudanças, não snapshot do sistema de arquivos nem bloqueio: um escritor concorrente pode modificar o conteúdo de formas que as verificações de metadados não detectem. Portanto, a exportação não garante uma visão consistente de um único instante quando outro processo grava na árvore de origem durante a operação. O fallback não-Unix usa abertura baseada em caminhos e tem proteção mais fraca contra corridas de diretório/symlink. No Linux, a publicação fixa o diretório-pai do destino por descritor; fora do Linux, permanece a limitação de corrida baseada em caminhos.

Um cliente MCP autorizado pode exfiltrar conteúdo que tenha permissão para ler. A detecção de segredos é heurística. O usuário pode expor um vault ao enviá-lo para um remoto Git inadequado.

## Verificação atual

Testes unitários cobrem contenção de caminhos e limites; fixtures hostis cobrem traversal, symlink e prompt injection; testes do protocolo MCP comprovam ausência de superfície de escrita; testes do scanner de segredos comprovam que os bytes encontrados nunca aparecem na saída.

## Verificação da importação, exportação e migração futura

A importação da Fase 6 possui testes hostis para escape por symlink na origem, colisões de nomes, frontmatter inválido, wikilinks quebrados/ambíguos, anexos executáveis disfarçados e SVG, limite por arquivo, aviso agregado, rollback após falha de instalação e recuperação por journal. A verificação da exportação cobre publicação byte a byte, preservação da origem, colisões, rejeição de symlinks e arquivos especiais, sobreposição de caminhos, falha no staging e substituição do diretório-pai no Linux. Esses testes não provam consistência de snapshot contra escritores concorrentes na origem. Testes de interrupção e rollback de migração pertencem à implementação futura de upgrade.
