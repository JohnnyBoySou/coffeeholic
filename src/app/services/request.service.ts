import { invoke as tauriInvoke } from "@tauri-apps/api/core";

// Helper para garantir que invoke está disponível
function getInvoke() {
  if (typeof tauriInvoke !== "function") {
    throw new Error(
      "Tauri invoke is not available. Make sure you're running the app with 'npm run tauri:dev' instead of 'npm run dev'."
    );
  }
  return tauriInvoke;
}

export interface Request {
  id: string;
  name: string;
  collection_id: string;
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
  id: string;
  name: string;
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
  async findAll(page = 1, limit = 10): Promise<Request[]> {
    const invoke = getInvoke();
    return await invoke<Request[]>("invoke_router", {
      route: "requests/find_all",
      args: { page, limit },
    });
  },

  async findByCollectionId(collectionId: string, page = 1, limit = 10): Promise<Request[]> {
    const invoke = getInvoke();
    return await invoke<Request[]>("invoke_router", {
      route: "requests/find_by_collection_id",
      args: { collection_id: collectionId, page, limit },
    });
  },

  async findById(id: string): Promise<Request> {
    const invoke = getInvoke();
    return await invoke<Request>("invoke_router", {
      route: "requests/find_by_id",
      args: { id },
    });
  },

  async findByQuery(query: string, page = 1, limit = 10): Promise<Request[]> {
    const invoke = getInvoke();
    return await invoke<Request[]>("invoke_router", {
      route: "requests/find_by_query",
      args: { query, page, limit },
    });
  },

  async create(data: Omit<Request, "id" | "created_at" | "updated_at">): Promise<Request> {
    const invoke = getInvoke();
    return await invoke<Request>("invoke_router", {
      route: "requests/create",
      args: data,
    });
  },

  async update(id: string, data: Partial<Request>): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "requests/update",
      args: { id, ...data },
    });
  },

  async delete(id: string): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "requests/delete",
      args: { id },
    });
  },

  async send(config: RequestConfig): Promise<ResponseData> {
    const invoke = getInvoke();
    return await invoke<ResponseData>("invoke_router", {
      route: "requests/send",
      args: { config },
    });
  },
};
