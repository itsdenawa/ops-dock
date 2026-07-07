export type PaymentItem = {
  id: string;
  projectId?: string;
  serverId?: string;
  name: string;
  itemType: string;
  dueDate: string;
  amount?: number;
  currency?: string;
  provider?: string;
  notes?: string;
};

export type PaymentItemInput = {
  id?: string;
  projectId?: string;
  serverId?: string;
  name: string;
  itemType: string;
  dueDate: string;
  amount?: number;
  currency?: string;
  provider?: string;
  notes?: string;
};

export type DomainItem = {
  id: string;
  projectId: string;
  hostname: string;
  sslExpiresAt?: string;
  registrar?: string;
  paymentItemId?: string;
};

export type DomainItemInput = {
  id?: string;
  projectId: string;
  hostname: string;
  sslExpiresAt?: string;
  registrar?: string;
  paymentItemId?: string;
};
