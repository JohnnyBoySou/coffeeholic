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

export interface Environment {
  id: string;
  name: string;
  collection_id: string;
  variables: Record<string, string>;
  created_at: string;
}

export const EnvironmentService = {
  async findAll(collectionId?: string): Promise<Environment[]> {
    const invoke = getInvoke();
    if (collectionId) {
      return await invoke("invoke_router", {
        route: "environments/find_all",
        args: { collection_id: collectionId },
      });
    }
    return await invoke("invoke_router", { route: "environments/find_all", args: { collection_id: null } });
  },

  async create(collectionId: string, name: string, variables: Record<string, string>): Promise<Environment> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "environments/create",
      args: { collection_id: collectionId, name, variables },
    });
  },

  async delete(id: string): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "environments/delete",
      args: { id },
    });
  },

  async update(id: string, name: string, variables: Record<string, string>): Promise<void> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "environments/update",
      args: { id, name, variables },
    });
  },

  async findById(id: string): Promise<Environment | null> {
    const invoke = getInvoke();
    return await invoke("invoke_router", {
      route: "environments/find_by_id",
      args: { id },
    });
  },
};
