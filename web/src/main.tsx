import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import './shared/base.css'
import { Home } from './Home.tsx'
import { Shell } from './Shell.tsx'

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Shell
      siteTitle="Classic Games"
      home={
        <Home
          title="Classic Games"
          intro={
            <p>
              Pick a game and play. Want to build them yourself? Run{' '}
              <code>npm run learn</code>.
            </p>
          }
        />
      }
      renderGame={(game) => <game.Component key={game.id} />}
    />
  </StrictMode>,
)
