# Security Policy / Política de segurança

## English

Engcrate is a local-first application. Security reports must not contain real vault contents, credentials, access tokens, private keys or personal data.

### Supported version

The integrated `main` branch remains the private Linux beta, version 0.2.0-beta.1. The separate `audit/final-code-docs` branch is a 1.0.0 candidate under owner evaluation and still requires local revalidation and explicit acceptance. Neither is a public stable release.

### Reporting a vulnerability

- If GitHub Private Vulnerability Reporting is enabled for this repository, use that private reporting channel.
- Otherwise, contact the repository owner through the existing private communication channel.
- Do not open a public issue for an unpatched vulnerability.
- Provide a minimal reproduction using fictional data, affected version/commit, impact and relevant environment details.
- Redact secrets and private paths. Never attach a real knowledge instance.

Do not probe systems, accounts or repositories that you do not own or have explicit permission to test. A report does not authorize publication, exploitation or destructive testing.

### Security boundaries

Markdown note content is untrusted data. MCP is local stdio and read-only, but it is not an operating-system sandbox and does not restrict shell access by other processes. The documented filesystem TOCTOU and same-user process risks remain relevant. Do not describe these boundaries as eliminated.

## Português (Brasil)

O Engcrate é uma aplicação local. Relatos de segurança não devem conter conteúdo real de instâncias, credenciais, tokens de acesso, chaves privadas ou dados pessoais.

### Versão sob avaliação

A branch `main` integrada continua sendo o beta privado Linux, versão 0.2.0-beta.1. A branch separada `audit/final-code-docs` é uma candidata 1.0.0 em avaliação pelo responsável e ainda exige revalidação local e aceite explícito. Nenhuma das duas é um lançamento público estável.

### Como relatar uma vulnerabilidade

- Se o GitHub Private Vulnerability Reporting estiver habilitado neste repositório, use esse canal privado.
- Caso contrário, contate o responsável pelo repositório pelo canal privado já existente.
- Não abra uma issue pública para uma vulnerabilidade ainda não corrigida.
- Forneça reprodução mínima com dados fictícios, versão/commit afetado, impacto e detalhes relevantes do ambiente.
- Remova segredos e caminhos privados. Nunca anexe uma instância real de conhecimento.

Não teste sistemas, contas ou repositórios que não sejam seus ou para os quais você não tenha autorização explícita. Um relato não autoriza publicação, exploração nem testes destrutivos.

### Limites de segurança

O conteúdo das notas Markdown é dado não confiável. O MCP usa stdio local e é somente leitura, mas não é um sandbox do sistema operacional e não restringe o acesso ao shell por outros processos. Os riscos documentados de TOCTOU no sistema de arquivos e de processos sob o mesmo usuário continuam relevantes. Não declare que esses limites foram eliminados.
