import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './desktop/App';
import { api } from './shared/ipc/api';
import './shared/tokens.css';
import './desktop/desktop.css';
import './desktop/design.css';
import './desktop/bigpicture.css';
import './desktop/home.css';
import './desktop/language.css';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App api={api} />
  </StrictMode>,
);
