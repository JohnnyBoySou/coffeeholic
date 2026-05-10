import { CollectionsService as Wails } from "@bindings/services";

export interface Collection {
  id: string;
  name: string;
  created_at: string;
}

export const CollectionsService = {
  findAll(page = 1, limit = 10): Promise<Collection[]> {
    return Wails.FindAll(page, limit) as unknown as Promise<Collection[]>;
  },

  create(name: string): Promise<Collection> {
    return Wails.Create(name) as unknown as Promise<Collection>;
  },

  delete(id: string): Promise<void> {
    return Wails.Delete(id) as unknown as Promise<void>;
  },

  update(id: string, name: string): Promise<void> {
    return Wails.Update(id, name) as unknown as Promise<void>;
  },

  findById(id: string): Promise<Collection> {
    return Wails.FindByID(id) as unknown as Promise<Collection>;
  },

  findByQuery(query: string, page = 1, limit = 10): Promise<Collection[]> {
    return Wails.FindByQuery(query, page, limit) as unknown as Promise<Collection[]>;
  },

  export(id: string): Promise<string> {
    return Wails.Export(id) as unknown as Promise<string>;
  },
};
