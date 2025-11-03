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

export interface Collection {
  id: string;
  name: string;
  created_at: string;
}

export const CollectionsService = {
  async findAll(page = 1, limit = 10): Promise<Collection[]> {
    const invoke = getInvoke();
    console.log("CollectionsService.findAll - route: collections/find_all, args:", { page, limit });
    try {
      const result = await invoke<Collection[]>("invoke_router", {
        route: "collections/find_all",
        args: { page, limit },
      });
      console.log("CollectionsService.findAll - success:", result);
      return result;
    } catch (err) {
      console.error("CollectionsService.findAll - error:", err);
      throw err;
    }
  },

  async create(name: string): Promise<Collection> {
    const invoke = getInvoke();
    console.log("CollectionsService.create - route: collections/create, args:", { name });
    try {
      const result = await invoke<Collection>("invoke_router", {
        route: "collections/create",
        args: { name },
      });
      console.log("CollectionsService.create - success:", result);
      return result;
    } catch (err) {
      console.error("CollectionsService.create - error:", err);
      throw err;
    }
  },

  async delete(id: string): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "collections/delete",
      args: { id },
    });
  },

  async update(id: string, name: string): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "collections/update",
      args: { id, name },
    });
  },

  async findById(id: string): Promise<Collection> {
    const invoke = getInvoke();
    return await invoke<Collection>("invoke_router", {
      route: "collections/find_by_id",
      args: { id },
    });
  },

  async findByQuery(query: string, page = 1, limit = 10): Promise<Collection[]> {
    const invoke = getInvoke();
    return await invoke<Collection[]>("invoke_router", {
      route: "collections/find_by_query",
      args: { query, page, limit },
    });
  },

  async export(id: string): Promise<string> {
    const invoke = getInvoke();
    return await invoke<string>("invoke_router", {
      route: "collections/export",
      args: { id },
    });
  },

  /*
  async import(file: File): Promise<Collection> {
    const fileContent = await readTextFile(file?.path || file.name);
    return await invoke<Collection>("invoke_router", {
      route: "collections/import",
      args: { fileContent },
    });
  },*/
};
