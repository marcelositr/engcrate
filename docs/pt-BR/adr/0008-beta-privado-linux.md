# ADR 0008: beta privado primeiro no Linux e adiamento da prova multiplataforma

- Estado: Aceita
- Data: 2026-12-24
- Responsável pela decisão: Marcelo

## Contexto

O critério de sucesso do produto é o uso diário e contínuo pelo próprio dono. Tentar provar todas as plataformas-alvo antes de o dono usar o produto em um fluxo real atrasa a validação mais importante. O repositório é privado e a CI do GitHub Actions está pausada por decisão explícita do dono.

## Decisão

1. A Fase 5 é um beta privado somente no Linux. Linux é a única plataforma oferecida e validada durante esta etapa.
2. Windows e macOS continuam como alvos de longo prazo, mas isso é intenção interna do projeto, não promessa de suporte ao usuário. A documentação pública do produto não deve afirmar suporte atual ou iminente, publicar datas nem usar expressões como "em breve".
3. O código-fonte deve permanecer portável desde o início. Usar APIs de caminho da biblioteca padrão Rust e bloqueio portável de arquivos da biblioteca padrão (o registro usa `File::lock`, disponível no MSRV Rust 1.89); não presumir separadores, permissões, comportamento de processos/shell ou semântica de filesystem Unix. Formas hostis de caminhos Windows continuam sendo testadas como entrada mesmo quando os testes rodam no Linux. Hardening específico de Unix pode ser usado sob `cfg(unix)` quando não houver equivalente portável seguro, mas operações centrais do produto não podem ser desativadas somente porque o alvo não é Unix.
4. A prova multiplataforma, a matriz completa Linux/macOS/Windows da CI e os binários dessas plataformas ficam adiados até depois de Marcelo aprovar o uso real no Linux e decidir posteriormente pela abertura pública do repositório. Essas etapas exigem autorização explícita do dono. É uma mudança de sequência, não abandono dos alvos de plataforma.
5. O repositório permanece privado durante a Fase 5. Preparar arquivos de comunidade não publica o repositório nem o torna público. A CI continua pausada e não deve ser acionada sem autorização explícita do dono.

## Consequências

- O critério central de aceite da Fase 5 é instalação e uso real ponta a ponta no Linux pelo dono, incluindo captura, busca e conexão de cliente MCP.
- As declarações atuais de suporte são somente Linux. Relatórios históricos preservam o registro correto do que estava planejado na época e recebem esta decisão como regra superveniente.
- Portabilidade continua sendo requisito arquitetural, mas não existe alegação de compatibilidade de execução em Windows/macOS até a conclusão da prova adiada.
- Lançamento público, publicação no crates.io, distribuição multiplataforma e execução da matriz de CI estão fora da Fase 5.
