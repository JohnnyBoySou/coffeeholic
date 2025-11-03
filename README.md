# Coffeeholic - API Client

Um clone leve e rápido do Insomnia feito com Rust (Tauri), React, Vite e TailwindCSS.

## 📋 Pré-requisitos

Para rodar este projeto, você precisa ter instalado:

1. **Node.js** (versão 18 ou superior) e **npm**
   - Download: https://nodejs.org/
   - Verifique a instalação: `node --version` e `npm --version`

2. **Rust** e **Cargo**
   - Download: https://www.rust-lang.org/tools/install
   - Verifique a instalação: `rustc --version` e `cargo --version`

3. **Tauri CLI** (opcional, mas recomendado globalmente)
   ```bash
   npm install -g @tauri-apps/cli
   ```

## 🚀 Como Rodar o Projeto

### Instalar Dependências

Primeiro, instale as dependências do front-end:

```bash
npm install
```

### Rodar Front-end e Back-end Juntos (Modo Desenvolvimento)

O Tauri gerencia automaticamente o front-end (Vite) e o back-end (Rust) quando você executa:

```bash
npm run tauri dev
```

ou

```bash
tauri dev
```

Este comando vai:
1. ✅ Iniciar o servidor Vite do front-end na porta 1420
2. ✅ Compilar o código Rust do back-end
3. ✅ Abrir a janela da aplicação desktop com tudo funcionando

### Outros Comandos Úteis

```bash
# Rodar apenas o front-end (sem o Tauri)
npm run dev

# Build de produção
npm run tauri build

# Linting
npm run lint
npm run lint:fix

# Formatação
npm run format
```

## 📁 Estrutura do Projeto

```
coffeeholic/
├── src/                    # Front-end (React + TypeScript)
│   ├── app/
│   │   ├── features/       # Componentes da UI
│   │   ├── hooks/          # React hooks customizados
│   │   ├── routes/         # Rotas da aplicação
│   │   ├── services/       # Serviços para comunicação com Rust
│   │   └── utils/          # Utilitários
│   ├── App.tsx
│   └── main.tsx
├── src-tauri/              # Back-end (Rust)
│   ├── src/
│   │   ├── features/       # Features Rust (collections, requests, etc)
│   │   ├── db.rs          # Database
│   │   └── main.rs        # Entry point
│   └── Cargo.toml         # Dependências Rust
└── package.json           # Dependências Node.js
```

## 🛠️ Tecnologias

- **Front-end**: React 19 + TypeScript + Vite + TailwindCSS
- **Back-end**: Rust + Tauri 2
- **Database**: SQLite (via rusqlite)
- **HTTP Client**: reqwest

## 💡 Dicas

- O hot reload funciona tanto no front-end quanto no back-end
- A primeira compilação do Rust pode demorar alguns minutos
- O banco de dados SQLite é criado automaticamente na primeira execução
