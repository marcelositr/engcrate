# Histórico de versões

As mudanças relevantes do produto são registradas aqui. O versionamento SemVer do produto é independente das versões do formato Markdown e do schema interno do índice de busca.

## [1.0.0] — candidata de release da Fase 6 (aguardando aceite do dono; ainda não integrada à main)

- Importação de Markdown e vault Obsidian com planejamento dry-run, aplicação explícita, recuperação conservadora, proteção contra colisões e tratamento de anexos.
- Exportação independente de Markdown e anexos com planejamento dry-run, publicação explícita e regras que impedem sobrescrita do destino.
- Bloqueio seguro de criação nativa de conteúdo quando documentos gerenciados usam versões de schema desconhecidas ou não suportadas.
- Documentação ampliada de compatibilidade, separando versões do produto, instância, documento, registro e índice.
- Varredura de filesystem limitada na importação e exportação; validação de conteúdo gerenciado iterativa; abertura e detecção de alterações de arquivos de origem reforçadas.
- A validação de anexos agora rejeita placeholders `.gitkeep` não vazios e raízes SVG com namespace; somente `.gitkeep` vazio é ignorado.
- Lock portável de arquivos para o registro e sincronização adicional de arquivos/diretórios durante publicação em Unix.
- A linha de base `phase-6-1.0`, no commit `4ceb290`, passou na suíte Linux executada pelo responsável: 181 aprovados, 0 falhas e 1 ignorado. As correções adicionais da auditoria final estão isoladas em `audit/final-code-docs` e aguardam revalidação local. As evidências da linha de base e limitações residuais estão no [relatório candidato da Fase 6](docs/pt-BR/fase-6.md).
- A documentação candidata bilíngue foi revisada e corrigida; a branch de auditoria final ainda exige revalidação local pelo responsável e aceite explícito para o release. Não existe comando de upgrade/migração porque nenhum formato de conteúdo mais novo foi definido.

## [0.2.0-beta.1] - 2026-12-25

Primeiro candidato ao beta privado Linux.

- Base de conhecimento local para engenharia, com Markdown como conteúdo canônico e Git para sincronização manual.
- Fluxos CLI para inicialização e seleção de instâncias, captura, projetos, decisões, notas, validação, diagnóstico e consulta de versão.
- Busca local FTS5 com índice SQLite reconstruível.
- Servidor MCP local, somente leitura via stdio, com oito ferramentas de leitura documentadas.
- Recuperação explícita do registro local de instâncias corrompido, preservando os bytes originais em um backup exclusivo.
- Linux é a única plataforma oferecida e validada neste beta privado.
- Importação, exportação e upgrade não fazem parte desta versão.
