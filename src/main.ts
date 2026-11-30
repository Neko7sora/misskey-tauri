import "./styles.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("root element not found");
}

root.innerHTML = `
  <main class="redirect-shell">
    <section class="redirect-card">
      <p class="redirect-label">Misskey</p>
      <h1>デスクトップアプリの開発用ページ</h1>
      <p class="redirect-copy">アプリを起動するには、プロジェクトのフォルダで <code>npm run tauri:dev</code> を実行してください。</p>
    </section>
  </main>
`;
