import { FoldersService as Wails } from "@bindings/services";

export interface Folder {
  id: string;
  name: string;
  collection_id: string;
  created_at: string;
}

export const FolderService = {
  findByCollectionId(collectionId: string): Promise<Folder[]> {
    return Wails.FindByCollectionID(collectionId) as unknown as Promise<Folder[]>;
  },

  findById(id: string): Promise<Folder> {
    return Wails.FindByID(id) as unknown as Promise<Folder>;
  },

  create(collectionId: string, name: string): Promise<Folder> {
    return Wails.Create(collectionId, name) as unknown as Promise<Folder>;
  },

  update(id: string, name: string): Promise<void> {
    return Wails.Update(id, name) as unknown as Promise<void>;
  },

  delete(id: string): Promise<void> {
    return Wails.Delete(id) as unknown as Promise<void>;
  },
};
