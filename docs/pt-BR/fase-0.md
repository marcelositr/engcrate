# Relatório da Fase 0

Estado: entregáveis documentais preparados; auditoria do Muçarelo pendente.

Incluído: especificação do produto, contrato de formato, comandos CLI, contrato MCP, compatibilidade/migração, schemas JSON, exemplos inteiramente fictícios dos oito tipos, seis ADRs, modelo de ameaças e spike descartável Rust/SQLite FTS5. A documentação detalhada normativa está em inglês; esta página resume a fase em português.

O spike em `fts5-spike/` cria tabela FTS5 em memória, indexa texto fictício em português/inglês, testa busca por `cafe` contra `Café` e busca por termo inglês. O workflow executa em Linux, macOS e Windows e publica artefatos por plataforma. Os resultados reais devem ser registrados em `docs/en/phase-0-report.md` após os runs. Até lá, nenhum teste multiplataforma é declarado aprovado.

Pendências pré-beta: reservar o nome `engcrate` no crates.io e verificar manualmente `engcrate.com.br`. O RDAP do Registro.br retornou 403 para a consulta automatizada; não equivale a domínio livre.

Fora do escopo: código do produto, CLI, servidor MCP, importador/exportador, IA, telemetria, tarefas, colaboração e qualquer dado pessoal/de cliente. Não fazer merge sem auditoria e autorização explícita.
