import client from './client';

export interface LoginParams {
  username: string;
  password: string;
}

export interface RegisterParams {
  username: string;
  password: string;
}

export interface User {
  id: number;
  username: string;
  role: string;
}

export interface AuthResponse {
  token: string;
  user: User;
}

export const authApi = {
  login: (data: LoginParams) => client.post<AuthResponse>('/api/auth/login', data),
  register: (data: RegisterParams) => client.post<AuthResponse>('/api/auth/register', data),
  me: () => client.get<User>('/api/auth/me'),
};
