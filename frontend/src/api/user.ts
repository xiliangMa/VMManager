import client from './client';

export interface User {
  id: number;
  username: string;
  role: string;
  created_at: string;
}

export interface UpdateUserParams {
  username?: string;
  role?: string;
}

export const userApi = {
  list: (page?: number, limit?: number) =>
    client.get<User[]>('/api/users', { params: { page, limit } }),
  
  get: (id: number) => client.get<User>(`/api/users/${id}`),
  
  update: (id: number, data: UpdateUserParams) => client.put<User>(`/api/users/${id}`, data),
  
  delete: (id: number) => client.delete(`/api/users/${id}`),
};
