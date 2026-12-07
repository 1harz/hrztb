# hrztb

Barra de tarefas flutuante, modular e leve para **Windows 10/11**, escrita em **Rust + Tauri v2**, inspirada no visual do **macOS** e na barra inteligente do **[Lucent](https://github.com/Ayoub-Yone/Lucent)**.

## Recursos

- **Barra única flutuante em vidro escuro:** registrada como `AppBar` inferior do Windows (`SHAppBarMessage`) para que janelas maximizadas encaixem logo acima dela.
- **Botão Iniciar + Apps fixados e abertos:** ícones reais extraídos dos aplicativos do Windows, indicador de janela ativa/em foco e menu de contexto (fixar, desafixar, nova janela, fechar).
- **Busca integrada:** campo `Pesquisar ou abrir` direto na barra para focar janelas abertas ou abrir apps/comandos.
- **Widgets em tempo real (backend 100% Rust / Win32):**
  - **Mídia:** controles de reproduzir/pausar, anterior e próxima.
  - **Calendário:** badge com dia da semana e data atual.
  - **RAM e CPU:** monitoramento em tempo real via Win32 (`GlobalMemoryStatusEx` e `GetSystemTimes`).
  - **Volume:** controle via Windows Core Audio (scroll do mouse ajusta o volume, clique silencia).
  - **Idioma do teclado:** layout ativo via `GetKeyboardLayout`.
  - **Relógio e data** + **Control Center** flutuante com toggles rápidos.
- **Proteção da barra nativa:** oculta a barra padrão do Windows enquanto ativo e a restaura automaticamente ao sair ou pelo ícone na bandeja do sistema (System Tray).

## Como executar

```powershell
.\run.ps1
```

Ou diretamente via Tauri CLI (com Rust e MinGW-w64 no `PATH`):

```powershell
npm run tauri dev
```

### Build de produção (Release)

```powershell
npm run tauri build
```

## Inspirações

- **[Lucent](https://github.com/Ayoub-Yone/Lucent)** — inspiração principal para o formato de barra flutuante única com widgets modulares.
- **macOS (Dock & Control Center)** — inspiração estética para translucidez, organização limpa e painel de controle rápido.
