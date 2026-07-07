export type RemoteFileEntry = {
  name: string;
  path: string;
  isDir: boolean;
  isFile: boolean;
  size?: number;
  modifiedAt?: string;
  version?: string;
};

export type RemoteFileContent = {
  projectId: string;
  path: string;
  content?: string;
  binary: boolean;
  size: number;
  version: string;
};

export type RemoteWriteResult = {
  projectId: string;
  path: string;
  version: string;
  backupPath?: string;
  savedAt: string;
};
