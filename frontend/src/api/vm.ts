import client from './client';

export interface VM {
  id: number;
  name: string;
  template_id: number;
  owner_id: number;
  status: string;
  vnc_port: number | null;
  created_at: string;
}

export interface CreateVMParams {
  name: string;
  template_id: number;
  config?: string;
}

export const vmApi = {
  list: (page?: number, limit?: number) => 
    client.get<VM[]>('/api/vms', { params: { page, limit } }),
  
  get: (id: number) => client.get<VM>(`/api/vms/${id}`),
  
  create: (data: CreateVMParams) => client.post<VM>('/api/vms', data),
  
  start: (id: number) => client.post(`/api/vms/${id}/start`),
  
  stop: (id: number) => client.post(`/api/vms/${id}/stop`),
  
  restart: (id: number) => client.post(`/api/vms/${id}/restart`),
  
  delete: (id: number) => client.delete(`/api/vms/${id}`),
};
