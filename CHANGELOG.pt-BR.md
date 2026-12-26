# Histórico de versões

As mudanças relevantes do produto são registradas aqui. O versionamento SemVer do produto é independente das versões do formato Markdown e do schema interno do índice de busca.

## [1.0.0] — candidata de release da Fase 6 (aguardando aceite do dono; ainda não integrada à main)

- Importação de Markdown e vault Obsidian com planejamento dry-run, aplicação explícita, recuperação conservadora, proteção contra colisões e tratamento de anexos.
- Exportação independente de Markdown e anexos com planejamento dry-run, publicação explícita e regras que impedem sobrescrita do destino.
- Bloqueio seguro de criação nativa de conteúdo quando documentos gerenciados usam versões de schema desconhecidas ou não suportadas.
- Documentação ampliada de compatibilidade, separando versões do produto, instância, documento, registro e índice.
- A suíte local completa de testes Linux, incluindo os casos hostis da Fase 6, passou: 155 aprovados, 0 falhas e 1 benchmark manual ignorado. As evidências executadas pelo dono e as limitações residuais estão no [relatório candidato da Fase 6](docs/pt-BR/fase-6.md).
- A revisão documental bilíngue foi concluída e os metadados do pacote estão em `1.0.0`. A validação local e o aceite explícito do dono para o release continuam pendentes. Não existe comando de upgrade/migração porque nenhum formato de conteúdo mais novo foi definido.

## [0.2.0-beta.1] - 2026-12-25

Primeiro candidato ao beta privado Linux.

- Base de conhecimento local para engenharia, com Markdown como conteúdo canônico e Git para sincronização manual.
- Fluxos CLI para inicialização e seleção de instâncias, captura, projetos, decisões, notas, validação, diagnóstico e consulta de versão.
- Busca local FTS5 com índice SQLite reconstruível.
- Servidor MCP local, somente leitura via stdio, com oito ferramentas de leitura documentadas.
- Recuperação explícita do registro local de instâncias corrompido, preservando os bytes originais em um backup exclusivo.
- Linux é a única plataforma oferecida e validada neste beta privado.
- Importação, exportação e upgrade não fazem parte desta versão.
