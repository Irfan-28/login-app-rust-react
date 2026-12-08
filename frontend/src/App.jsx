import { useState } from 'react'
import './App.css'

// Actix Web backend — see backend/src/main.rs
const API_URL = 'http://localhost:7000/api/login'

export default function App() {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [loading, setLoading] = useState(false)
  const [errorMessage, setErrorMessage] = useState('')
  const [loggedInEmail, setLoggedInEmail] = useState('')

  async function onSubmit(event) {
    event.preventDefault()
    setErrorMessage('')

    if (!email.trim() || !password) {
      setErrorMessage('Please enter both email and password.')
      return
    }

    setLoading(true)
    try {
      const res = await fetch(API_URL, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ email: email.trim(), password }),
      })

      const data = await res.json().catch(() => null)

      if (res.ok && data?.success) {
        setLoggedInEmail(data.email ?? email.trim())
        setPassword('')
      } else {
        setErrorMessage(data?.message ?? `Login failed (HTTP ${res.status}).`)
      }
    } catch {
      setErrorMessage(
        'Could not reach the server. Is the backend running on port 7000?',
      )
    } finally {
      setLoading(false)
    }
  }

  function logout() {
    setEmail('')
    setPassword('')
    setLoggedInEmail('')
    setErrorMessage('')
  }

  // ================= LOGGED IN =================
  if (loggedInEmail) {
    return (
      <div className="page">
        <div className="card">
          <div className="success-card" role="status" aria-live="polite">
            <div className="success-icon" aria-hidden="true">
              ✓
            </div>
            <h1>Login Successful</h1>
            <p>Signed in as {loggedInEmail}</p>
            <button type="button" className="btn btn-on-green" onClick={logout}>
              Sign out
            </button>
          </div>
        </div>
      </div>
    )
  }

  // ================= LOGIN FORM =================
  return (
    <div className="page">
      <div className="card">
        <div className="brand">
          <h1>Welcome back</h1>
          <p>Enter your credentials to sign in</p>
        </div>

        <form noValidate onSubmit={onSubmit}>
          <div className="field">
            <label htmlFor="email">Email</label>
            <input
              id="email"
              name="email"
              type="email"
              placeholder="you@example.com"
              autoComplete="username"
              value={email}
              onChange={(e) => setEmail(e.target.value)}
              required
            />
          </div>

          <div className="field">
            <label htmlFor="password">Password</label>
            <input
              id="password"
              name="password"
              type="password"
              placeholder="Enter your password"
              autoComplete="current-password"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
              required
            />
          </div>

          {errorMessage && (
            <div className="error" role="alert">
              {errorMessage}
            </div>
          )}

          <button className="btn btn-primary" type="submit" disabled={loading}>
            {loading ? 'Signing in…' : 'Login'}
          </button>
        </form>

        <p className="hint">
          Demo account: admin@example.com &nbsp;/&nbsp; admin@123
        </p>
      </div>
    </div>
  )
}
