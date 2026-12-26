# Desenho da importação

Estado: desenho aprovado da importação. Importação e exportação independente estão implementadas na branch candidata 1.0 isolada `fix/import-recovery-roll-forward`. A suíte Linux executada pelo responsável na branch atual passou em 195 testes, com 0 falhas e 1 ignorado; esta é evidência local, não resultado de CI. O aceite do responsável para o release continua pendente. Upgrade/migração não está implementado porque nenhum formato de conteúdo mais novo foi definido.

## Mapeamento de destinos aprovado

O layout da instância é fechado. A importação não pode criar uma nova pasta na raiz nem inventar destinos fora do formato aprovado.

| Conteúdo importado | Destino |
|---|---|
| Captura identificada | `inbox/` |
| Estado de projeto | `projects/<slug>/state.md` |
| Decisão de projeto | `projects/<slug>/decisions/` |
| Nota genérica com projeto | `projects/<slug>/notes/` |
| Nota genérica sem projeto | `reference/`, preservando abaixo dela a estrutura relativa da origem |
| Outro material de referência | `reference/` |
| Anexos permitidos | `attachments/` |

O destino `notes/` na raiz está explicitamente proibido. Diretórios aprovados podem conter subdiretórios; nenhuma nova pasta na raiz da instância pode ser introduzida.

## Fluxo de processamento

1. Resolver e validar o diretório de origem e a instância de destino.
2. Inventariar entradas sem seguir links simbólicos. Ignorar `.obsidian/` e `.git/`.
3. Ler Markdown como UTF-8 limitado. Identificar anexos pelos bytes reais, nunca apenas pela extensão ou MIME declarado.
4. Interpretar o frontmatter. Preservar o frontmatter desconhecido da origem, literalmente, no corpo do documento importado e relatar suas chaves; nunca descartá-lo silenciosamente.
5. Classificar capturas, estados de projeto e decisões somente quando houver evidência explícita. Outras notas sem projeto tornam-se referências.
6. Construir o mapa completo de destinos antes de resolver links. Converter somente wikilinks inequívocos em links Markdown relativos. Preservar e relatar wikilinks não resolvidos ou ambíguos; nunca adivinhar.
7. Construir o plano completo de dry-run e relatar importações, conversões, exclusões, colisões, campos desconhecidos, links não resolvidos e crescimento dos anexos.
8. Recusar a aplicação se algum destino já existir ou se várias entradas resultarem no mesmo destino. Nunca sobrescrever.
9. Para `--apply` explícito, preparar arquivos em `.engcrate/tmp/`, gravar journal de recuperação, instalar arquivos sem sobrescrita e verificar o resultado. A árvore de origem é somente leitura.
10. Em falha relatada, remover somente arquivos cujo conteúdo ainda corresponda ao payload preparado pela transação. Preservar arquivos alterados e o journal quando o rollback não puder ser concluído.

## Contrato da CLI

- `engcrate import <SOURCE>`: dry-run por padrão; nenhuma escrita no destino.
- `engcrate import <SOURCE> --json`: relatório de dry-run em formato legível por máquina.
- `engcrate import <SOURCE> --apply`: aplicação explícita depois do planejamento.
- `engcrate import recover <JOURNAL>`: roll-forward idempotente a partir de um journal de transação retido. Instala payloads preparados e verificados que ainda estejam ausentes e preserva destinos que já correspondam ao journal.

O comando de importação nunca faz commit nem push.

## Limites de varredura da importação

O scanner da origem é limitado a 4.096 entradas de filesystem, 32 níveis de diretório, 500 arquivos Markdown, 1 MiB por arquivo Markdown e 256 MiB de bytes lidos no total. A inspeção do tamanho agregado dos anexos já existentes no destino também é limitada a 4.096 entradas e 32 níveis de diretório. Exceder um orçamento global de inspeção da origem ou do destino aborta o planejamento; não produz importação parcial considerada bem-sucedida.

## Anexos

Seguir a [ADR 0010](adr/0010-politica-de-anexos.md): somente JPEG, PNG, GIF, WebP, PDF e texto puro UTF-8; SVG e formatos executáveis são excluídos; 10 MiB por arquivo; aviso acima de 100 MiB agregados sem bloqueio. A extensão armazenada é determinada pelo conteúdo detectado. Divergência com a extensão da origem é relatada.

## Garantias e limites transacionais

O staging e o journal de recuperação versão 2 permitem roll-forward retomável e idempotente. A instalação ocorre arquivo por arquivo, sem sobrescrita. Uma atualização de árvore com vários arquivos não é globalmente atômica em Linux, macOS e Windows; a implementação não pode afirmar o contrário. Cada registro de payload no journal contém o tamanho esperado em bytes e o resumo SHA-256. A recuperação verifica ambos antes da instalação. Se um payload preparado estiver ausente, a recuperação só aceita esse item quando o destino já existir como arquivo regular e corresponder ao tamanho e ao resumo registrados; caso contrário, interrompe sem modificar os destinos. Destinos alterados, conflitantes, simbólicos ou inseguros nunca são sobrescritos. A recuperação faz uma pré-verificação da transação antes de instalar arquivos ausentes. Se a instalação for interrompida, o journal e a área de staging permanecem disponíveis para que outra execução possa retomar a recuperação. O staging só é removido depois que a verificação dos destinos termina com sucesso. Uma falha relatada pode, portanto, deixar um journal pendente, que precisa ser recuperado antes que operações normais de conteúdo sejam retomadas.

## Fora do escopo explícito

Este desenho de importação não cobre upgrade/migração, comportamento de plugin Obsidian, gerenciador de tarefas, embeddings, escrita MCP, operações Git automáticas nem novas pastas na instância. O comando separado `export <DESTINATION> [--apply] [--json]` está documentado no [contrato de comandos da CLI](../en/commands.md).
