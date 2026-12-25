# Histórico de versões

As mudanças relevantes do produto são registradas aqui. O versionamento SemVer do produto é independente das versões do formato Markdown e do schema interno do índice de busca.

## [0.2.0-beta.1] - 2026-12-25

Primeiro candidato ao beta privado Linux.

- Base de conhecimento local para engenharia, com Markdown como conteúdo canônico e Git para sincronização manual.
- Fluxos CLI para inicialização e seleção de instâncias, captura, projetos, decisões, notas, validação, diagnóstico e consulta de versão.
- Busca local FTS5 com índice SQLite reconstruível.
- Servidor MCP local, somente leitura via stdio, com oito ferramentas de leitura documentadas.
- Recuperação explícita do registro local de instâncias corrompido, preservando os bytes originais em um backup exclusivo.
- Linux é a única plataforma oferecida e validada neste beta privado.
- Importação, exportação e upgrade não fazem parte desta versão.
