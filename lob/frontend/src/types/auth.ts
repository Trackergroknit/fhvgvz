// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
export interface AuthUser {
  id: string
  email: string
  displayName: string
}

export interface LoginPayload {
  email: string
  password: string
  captchaToken: string
}

export interface RegisterPayload {
  email: string
  password: string
  captchaToken: string
}

export interface AuthSession {
  user: AuthUser
  token: string
}
