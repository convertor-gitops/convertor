import React from 'react'
import { createRoot } from 'react-dom/client'
import './convertor/tokens.css'
import './convertor/bundle.css'
import './convertor/base.css'
import './styles.css'
import { App } from './App.jsx'

createRoot(document.getElementById('root')).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
)
