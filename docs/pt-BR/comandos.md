# Comandos implementados na Fase 1

Este documento cobre somente os comandos entregues nesta fase. Não representa tradução integral do contrato da CLI 1.0. A instalação a partir do checkout é feita com cargo install --path .; a CI também testa a instalação em um prefixo isolado.

- `init [CAMINHO]`: inicializa um diretório vazio, cria marcador, README da instância, AGENTS.md, .gitignore, estrutura de pastas e oito modelos. Registra a instância, mas não altera a seleção padrão.
- `capture [TEXTO]`: captura somente o corpo Markdown. Sem TEXTO, lê stdin quando redirecionado. Gera UUID, datas UTC RFC3339, título da primeira linha não vazia e nome estável com data e slug em inbox/.
- `project new <slug>`: cria projects/<slug>/state.md e as pastas decisions/ e notes/.
- `decision new <projeto> <slug>`: cria uma decisão proposta na pasta decisions/ de um projeto existente.
- `validate [--strict] [--json]`: valida frontmatter pelo schema da Fase 0 e confere links relativos. Destino ausente gera aviso; --strict transforma avisos em erros.
- `doctor [--json]`: mostra o caminho do registro local e a origem da instância resolvida, ou o motivo acionável da falha.
- `instance register <CAMINHO> [--label RÓTULO]`, `instance list`, `instance use <UUID>`, `instance current`.
- `--instance <CAMINHO|UUID>` substitui variável de ambiente, descoberta por diretório ancestral e seleção padrão do registro. Coloque essa opção global antes do comando.

Captura não pergunta tipo, projeto, tags, coleção, título ou datas. O título é a primeira linha não vazia, com espaços externos removidos. O corpo permanece preservado.

## Resolução da instância

A ordem aprovada na Fase 0 continua: --instance, ENGCRATE_INSTANCE, marcador ancestral mais próximo e active_instance_id do registro. Uma seleção inválida falha sem fallback silencioso.

## Validação

São verificados os Markdown gerenciados em inbox/, projects/, reference/ e archive/. README e AGENTS.md da instância não exigem frontmatter. Os modelos editáveis em templates/ não são validados como notas. Links que escapam da raiz são erros; destinos ausentes são avisos, salvo em modo estrito.
