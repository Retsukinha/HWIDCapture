# HWID Capture

Aplicativo portátil para Windows, construído com Tauri, que captura identificadores locais de hardware e gera um HWID composto em SHA-256.

## Uso

1. Baixe `HWID Capture 1.0.0 Portable.exe` na área **Releases**.
2. Execute o programa e inicie a captura manualmente.
3. Confira os identificadores apresentados.
4. Salve o relatório somente quando realmente precisar compartilhá-lo com o responsável pela autorização.

## Privacidade

- A captura é iniciada manualmente pelo usuário.
- O aplicativo não realiza conexões de rede nem possui telemetria.
- Os valores só são exportados quando o usuário escolhe salvar um relatório local.
- Os identificadores são dados sensíveis e não devem ser publicados.

## Desenvolvimento

```powershell
npm install
npm run tauri dev
```

## Executável portátil

```powershell
npm run tauri build -- --no-bundle
```
