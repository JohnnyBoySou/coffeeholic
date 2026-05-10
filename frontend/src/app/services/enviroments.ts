import { EnvironmentsService as Wails } from "@bindings/services";

export interface Environment {
  id: string;
  name: string;
  collection_id: string;
  variables: Record<string, string>;
  created_at: string;
}

export const EnvironmentService = {
  findAll(collectionId?: string): Promise<Environment[]> {
    return Wails.FindAll(collectionId ?? "") as unknown as Promise<Environment[]>;
  },

  create(collectionId: string, name: string, variables: Record<string, string>): Promise<Environment> {
    return Wails.Create(collectionId, name, variables) as unknown as Promise<Environment>;
  },

  delete(id: string): Promise<void> {
    return Wails.Delete(id) as unknown as Promise<void>;
  },

  update(id: string, name: string, variables: Record<string, string>): Promise<void> {
    return Wails.Update(id, name, variables) as unknown as Promise<void>;
  },

  findById(id: string): Promise<Environment | null> {
    return Wails.FindByID(id) as unknown as Promise<Environment | null>;
  },

  interpolate(text: string, variables: Record<string, string>): Promise<string> {
    return Wails.Interpolate(text, variables) as unknown as Promise<string>;
  },
};
