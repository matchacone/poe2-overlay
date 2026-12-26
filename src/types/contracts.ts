export type ModuleId =
  | 'overlay-shell'
  | 'item-parser'
  | 'market-client'
  | 'price-check'
  | 'currency-exchange'
  | 'gear-compare';

export interface IpcError {
  code: string;
  message: string;
}

export interface HealthStatus {
  appName: string;
  version: string;
  status: 'ok';
  modules: ModuleId[];
}
