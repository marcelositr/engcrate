# Instalação no Linux

O Engcrate 1.0.0 está atualmente como candidata privada, ainda não lançada, para Linux na main. O repositório é privado; é necessário ter acesso a ele. Nenhuma tag de release ou pacote/binário público foi publicado.

## Requisitos

- Linux.
- Rust 1.89 ou mais recente, MSRV declarado da candidata 1.0.0.
- Compilador C e linker funcionais. A compilação da SQLite incorporada compila código C nativo; não é necessário instalar a SQLite do sistema.
- Git, para instalar diretamente do repositório privado.

Instale a toolchain Rust pela distribuição oficial do rustup e confira se `cargo`, `rustc`, um compilador C e um linker estão disponíveis no shell.

## Instalar do repositório Git privado

Configure primeiro a autenticação Git para o repositório privado. O Cargo usa o Git para obter o código, portanto as credenciais precisam funcionar normalmente pelo cliente Git da máquina.

```sh
cargo install --git https://github.com/marcelositr/engcrate.git --branch main --locked
```

O Cargo instala o executável `engcrate` no diretório de binários configurado, normalmente `~/.cargo/bin`. Esse diretório precisa estar no `PATH`. Esse método instala somente o executável, não instala as páginas man do sistema.

Confira a instalação:

```sh
engcrate version
engcrate --help
```

## Instalar o executável e as páginas man

A partir de um checkout da main, execute:

```sh
make build
sudo make install
```

Isso compila o executável Release e instala o binário em `/usr/local/bin` e as páginas man da seção 1 em `/usr/local/share/man/man1`. Para empacotamento e instalação em diretório temporário, sobrescreva `PREFIX`, `BINDIR`, `MANDIR` ou `DESTDIR`. Consulte o [guia das páginas man Unix](paginas-man.md).

## Instalar a partir de um checkout existente

Na raiz do repositório, usando a branch ou tag que deseja instalar. O beta privado atual está integrado à `main`:

```sh
make install
```

Esse método instala o executável e as páginas man pelo Makefile. Para instalar somente o executável com Cargo, use `cargo install --path . --locked`.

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
