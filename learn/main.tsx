import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '../src/index.css'
import './learn.css'
import App from '../src/App.tsx'
import { CrashNotice } from './CrashNotice.tsx'
import { Guide } from './Guide.tsx'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <div className="learn">
      <CrashNotice>
        <App />
      </CrashNotice>
      <Guide />
    </div>
  </StrictMode>,
)
