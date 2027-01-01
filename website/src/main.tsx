import { createRoot } from 'react-dom/client';

const path = location.pathname.replace(/\/+$/, '');
if (
  /^\/(docs|preview|showcase|desktop|desktop-bg-preview|next)(\/|$)/.test(path)
) {
  // Keep bookmarked Kaioken pages accessible with their original styles.
  void import('./legacy');
} else {
  import('./KaioCode').then(({ default: KaioCode }) => {
    createRoot(document.getElementById('root')!).render(<KaioCode />);
  });
}
