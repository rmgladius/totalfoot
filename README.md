# TotalFoot

<p align="center"><img src="crates/app/assets/logo.png" alt="TotalFoot" width="420"></p>

**TotalFoot** é um jogo de técnico de futebol em Rust. Nasceu como uma cópia do [Brasfoot Next](https://github.com/Brasfoot-Next/brasfoot-next), a reescrita em Rust do Brasfoot 22-23, e segue o próprio caminho: energia que passa de um jogo para o outro, carga de treino, cargo em seleções com ranking de prestígio, estrelas, médico, Mercado da Base e muito mais.

> Projeto de fã, sem vínculo com os autores do Brasfoot nem com o projeto Brasfoot Next.

## O que tem de novo

As notas de cada versão ficam no jogo, em **Opções › Preferências › Notas de versão**, e na página de [Releases](https://github.com/rmgladius/totalfoot/releases).

- **Energia, treino e idade.** A energia passa de um jogo para o outro, jogar em casa cansa menos, o treino é leve, moderado ou pesado, e a idade pesa na recuperação e nas lesões.
- **Seleções.** Cargo em seleção com confiança, demissão e prêmios; o convite só chega com prestígio, e a força da seleção acompanha o ranking de técnicos.
- **Técnico automático opcional.** Pode ser desligado ao criar o jogo; ligado, ele corta parte das premiações.
- **Elenco e mercado.** Estrelas de prata, ouro e vermelha, prêmios por posição, bicho pela vitória com folga, Mercado da Base e renovação do elenco inteiro.

## Estrutura

| Pasta | Conteúdo |
|---|---|
| `crates/model` | Tipos de dados do jogo: jogador, clube, técnico, competição, calendário, partida |
| `crates/engine` | Motor de partida, táticas e a réplica do RNG do Java |
| `crates/simulation` | O loop do jogo sem interface: rodadas, competições, clubes da IA, mercado, envelhecimento e evolução |
| `crates/systems` | Sistemas de gestão: premiações, economia, base, staff, torcida, estádios e os demais |
| `crates/persistence` | Formato de save nativo (`.bfn`) e importador dos saves originais (`.s22`) |
| `crates/datapack` | Pacotes de dados (times, elencos, ligas, imagens), camadas de patches e a ferramenta `brasfoot-data` |
| `crates/i18n` | Tradutor (Fluent) |
| `crates/app` | O aplicativo (eframe/egui), binário `totalfoot` |
| `tools/` | Ferramentas de apoio: exportador Java dos dados originais, geradores de código |
| `locales/` | Catálogos de texto |
| `docs/` | Formato de save, patches e motor de partida |

## Baixando

Cada versão tem os executáveis prontos na página de [Releases](https://github.com/rmgladius/totalfoot/releases): Windows, Linux e macOS (Apple Silicon e Intel).

O jogo se atualiza sozinho: ao abrir, ele procura a versão mais nova nas Releases deste repositório, baixa e instala, e a versão nova vale a partir do próximo início (o botão **Reiniciar agora** faz isso na hora, salvando a carreira antes). A janela **Atualizações e versões** (na abertura e no menu Opções) liga e desliga a atualização automática e instala qualquer versão publicada, inclusive uma anterior.

As carreiras ficam em `~/.local/share/totalfoot` (no Windows, `C:\Users\<você>\.local\share\totalfoot`). Quem vem do Brasfoot Next tem a pasta `brasfoot-next` renomeada na primeira abertura, com carreiras e dados.

## Rodando

Precisa do Rust estável (edição 2024).

```sh
cargo run -p brasfoot-next --bin totalfoot   # abre o jogo
cargo test --workspace                       # roda os testes
```

Times, elencos e ligas vêm da tela **Patches**, na abertura do jogo. O [banco do TotalFoot](https://github.com/rmgladius/totalfoot-database) já vem cadastrado e é baixado na primeira vez.

## Lançando uma versão

1. Suba `version` em `crates/app/Cargo.toml`, escreva as notas da versão (`PATCH_NOTES` em `crates/app/src/screens/preferences.rs` e o texto em `locales/pt-BR/extras.ftl`), rode `cargo build -p brasfoot-next` e faça o commit. A mensagem desse commit vira as notas da Release, em português, para o jogador.
2. Envie a `main` e a tag: `git push origin main && git tag v1.0.1 && git push origin v1.0.1`.

A [esteira de release](.github/workflows/release.yml) compila o jogo para cada plataforma e publica a Release com os pacotes `totalfoot-<versão>-<plataforma>`, que é o que o atualizador do jogo procura.

## Documentação

- [`AGENTS.md`](AGENTS.md): como o projeto é organizado, regras do código e boas práticas, para quem contribui (gente ou IA).
- [`docs/save.md`](docs/save.md): o formato `.bfn` e o leitor de `.s22`.
- [`docs/avisos.md`](docs/avisos.md): os avisos (toasts) do jogo e o feed `notices.json`.
- [`docs/patches.md`](docs/patches.md): o formato dos pacotes de times, elencos e ligas, e como montar um patch.
- [`docs/motor.md`](docs/motor.md): o motor de partida e como ele é validado contra o original.
- [`tools/exporter/README.md`](tools/exporter/README.md): o exportador que gera as referências dos testes diferenciais.

## Licença e créditos

O código está sob a [GPL-3.0](LICENSE), a mesma do [Brasfoot Next](https://github.com/Brasfoot-Next/brasfoot-next), de onde ele vem; o histórico de commits do projeto original está preservado neste repositório.

O [banco de times](https://github.com/rmgladius/totalfoot-database) é uma cópia do [banco do Brasfoot Next](https://github.com/Brasfoot-Next/database), sob [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/deed.pt_BR).

A fonte do logo é a Barlow Condensed ([SIL Open Font License](tools/icon/fonts/OFL.txt)).
