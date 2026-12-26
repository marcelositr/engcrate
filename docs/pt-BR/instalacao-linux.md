# Instalação no Linux

O Engcrate é distribuído atualmente apenas como beta privado para Linux. O repositório é privado; é necessário ter acesso a ele. Estas instruções não representam uma promessa de instalação pública em outras plataformas.

## Requisitos

- Linux.
- Rust 1.88 ou mais recente para o beta integrado à `main`. A candidata 1.0/auditoria final declara Rust 1.89 como MSRV.
- Compilador C e linker funcionais. A compilação da SQLite incorporada compila código C nativo; não é necessário instalar a SQLite do sistema.
- Git, para instalar diretamente do repositório privado.

Instale a toolchain Rust pela distribuição oficial do rustup e confira se `cargo`, `rustc`, um compilador C e um linker estão disponíveis no shell.

## Instalar do repositório Git privado

Configure primeiro a autenticação Git para o repositório privado. O Cargo usa o Git para obter o código, portanto as credenciais precisam funcionar normalmente pelo cliente Git da máquina.

```sh
cargo install --git https://github.com/marcelositr/engcrate.git --branch main --locked
```

O Cargo instala o executável `engcrate` no diretório de binários configurado, normalmente `~/.cargo/bin`. Esse diretório precisa estar no `PATH`.

Confira a instalação:

```sh
engcrate version
engcrate --help
```

## Instalar a candidata 1.0 da auditoria

A candidata da auditoria final não está integrada à `main`. Use a branch privada `audit/final-code-docs` e Rust 1.89 ou superior ao testar essa candidata. Ela continua sendo uma candidata somente Linux, não um pacote 1.0 publicado.

## Instalar a partir de um checkout existente

Na raiz do repositório, usando a branch ou tag que deseja instalar. O beta privado atual está integrado à `main`:

```sh
cargo install --path . --locked
```

O executável será instalado no diretório de binários configurado pelo Cargo.

## Compilar e executar o binário Release local

Na raiz do repositório:

```sh
cargo build --release --locked
./target/release/engcrate version
./target/release/engcrate --help
```

O executável Release fica em `target/release/engcrate`. Esse método não instala nem copia o binário para outro local.

## Primeira instância

Crie uma instância em um diretório dedicado:

```sh
engcrate init ~/Engcrate
cd ~/Engcrate
engcrate doctor
engcrate today
```

A instância contém os dados do usuário. Mantenha-a separada do checkout do produto e não coloque notas pessoais, credenciais ou dados reais de projetos no repositório do Engcrate.

Consulte o [guia de primeiro uso](primeiro-uso.md) para o fluxo completo de captura, projeto, decisão, busca e MCP.

## Atualização

Este beta não oferece comando suportado de atualização automática ou migração de dados. Não presuma que substituir o executável executa uma migração de conteúdo. Faça backup da instância pelo fluxo Git habitual antes de trocar de versão e siga as instruções específicas de cada versão.

## Plataformas

Este beta é somente para Linux. Windows e macOS não são oferecidos nem validados atualmente. O código deve continuar portável, mas essa exigência de engenharia não é uma declaração de suporte.
