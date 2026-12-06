/// <reference types="vite/client" />

type ViteTypeOptions = {
  strictImportMetaEnv: unknown;
};

type ImportMetaEnv = {
  readonly VITE_PUBLIC_VOICEGECKO_URL: string;
};

type ImportMeta = {
  readonly env: ImportMetaEnv;
};
