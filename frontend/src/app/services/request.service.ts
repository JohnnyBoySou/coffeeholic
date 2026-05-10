import { RequestsService as Wails } from "@bindings/services";

export interface Request {
  id: string;
  name: string;
  collection_id: string;
  folder_id?: string;
  url: string;
  method: string;
  headers: Record<string, string>;
  body: string;
  created_at?: string;
  updated_at?: string;
  is_favorite?: boolean;
  is_active?: boolean;
}

export interface RequestConfig {
  id?: string;
  name?: string;
  url: string;
  method: string;
  headers: Record<string, string>;
  body: string;
}

export interface ResponseData {
  status: number;
  headers: Record<string, string>;
  body: string;
  duration_ms?: number;
}

export const RequestService = {
  findAll(page = 1, limit = 10): Promise<Request[]> {
    return Wails.FindAll(page, limit) as unknown as Promise<Request[]>;
  },

  findByCollectionId(collectionId: string, page = 1, limit = 10): Promise<Request[]> {
    return Wails.FindByCollectionID(collectionId, page, limit) as unknown as Promise<Request[]>;
  },

  findByFolderId(folderId: string, page = 1, limit = 10): Promise<Request[]> {
    return Wails.FindByFolderID(folderId, page, limit) as unknown as Promise<Request[]>;
  },

  findById(id: string): Promise<Request> {
    return Wails.FindByID(id) as unknown as Promise<Request>;
  },

  findByQuery(query: string, page = 1, limit = 10): Promise<Request[]> {
    return Wails.FindByQuery(query, page, limit) as unknown as Promise<Request[]>;
  },

  create(data: Omit<Request, "id" | "created_at" | "updated_at">): Promise<Request> {
    const input = {
      name: data.name,
      collection_id: data.collection_id,
      folder_id: data.folder_id ?? "",
      url: data.url,
      method: data.method,
      headers: data.headers ?? {},
      body: data.body ?? "",
    };
    return Wails.Create(input as never) as unknown as Promise<Request>;
  },

  update(id: string, data: Partial<Request>): Promise<void> {
    const update = {
      name: data.name ?? "",
      folder_id: data.folder_id ?? "",
      url: data.url ?? "",
      method: data.method ?? "",
      headers: data.headers ?? {},
      body: data.body ?? "",
    };
    return Wails.Update(id, update as never) as unknown as Promise<void>;
  },

  delete(id: string): Promise<void> {
    return Wails.Delete(id) as unknown as Promise<void>;
  },

  send(config: RequestConfig): Promise<ResponseData> {
    const payload = {
      url: config.url,
      method: config.method,
      headers: config.headers ?? {},
      body: config.body ?? "",
    };
    return Wails.Send(payload as never) as unknown as Promise<ResponseData>;
  },
};
