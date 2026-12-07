# hrztb — Barra de Tarefas estilo macOS para Windows (em Rust)

Aplicativo leve escrito em **Rust + Tauri v2** que traz para o Windows a experiência completa da barra do macOS:

- **Menu Bar (topo):** registrada como `AppBar` nativa do Windows (`SHAppBarMessage`) para que janelas maximizadas não fiquem por baixo, com efeito Acrylic, nome do app ativo em tempo real, indicadores de bateria, Wi-Fi, volume e relógio no formato macOS.
- **Dock (embaixo):** barra flutuante translúcida com efeito **magnification (zoom senoidal)**, ícones reais extraídos dos aplicativos do Windows, indicador de apps abertos, animação de bounce ao abrir, menu de contexto (fixar/desafixar/fechar), auto-ocultar inteligente e Lixeira dinâmica.
- **Control Center:** painel flutuante com controle real de volume (Windows Core Audio), toggles de Barra Nativa, Auto-Ocultar Dock, Zoom no Dock e atalhos rápidos do sistema.
- **Proteção da barra nativa:** oculta `Shell_TrayWnd` enquanto ativo e restaura automaticamente ao sair, via ícone na bandeja do sistema (System Tray) ou `Ctrl+C`.

## Como executar

### Modo desenvolvimento
```powershell
npm run tauri dev
```

### Gerar executável otimizado (Release)
```powershell
npm run tauri build
```
O executável final ficará em `src-tauri\target\release\hrztb.exe`.

> **Dica:** caso queira restaurar a barra de tarefas padrão do Windows a qualquer momento, clique no ícone do **Control Center** (canto superior direito) e desative **Barra Nativa**, ou clique com o botão direito no ícone **hrztb** na bandeja do sistema -> **Restaurar barra do Windows**.
