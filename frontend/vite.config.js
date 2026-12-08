import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  server: {
    // 5173 is used by the Vue app in LOGIN 2
    port: 5174,
  },
})
