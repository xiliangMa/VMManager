import client from './client';

export interface Template {
  id: number;
  name: string;
  description: string | null;
  disk_size: number | null;
  memory: number | null;
  vcpu: number;
  is_public: boolean;
  created_at: string;
}

export interface CreateTemplateParams {
  name: string;
  description?: string;
  file_path: string;
  disk_size?: number;
  memory?: number;
  vcpu?: number;
  is_public?: boolean;
}

export const templateApi = {
  list: (page?: number, limit?: number) =>
    client.get<Template[]>('/api/templates', { params: { page, limit } }),
  
  get: (id: number) => client.get<Template>(`/api/templates/${id}`),
  
  create: (data: CreateTemplateParams) => client.post<Template>('/api/templates', data),
  
  delete: (id: number) => client.delete(`/api/templates/${id}`),
};
