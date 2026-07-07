import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  DomainItem,
  DomainItemInput,
  PaymentItem,
  PaymentItemInput,
} from "../model/types";

let webDomains: DomainItem[] = [
  {
    id: "domain-api",
    projectId: "project-api",
    hostname: "api.example.com",
    sslExpiresAt: "2026-07-18",
    registrar: "Cloudflare",
    paymentItemId: "payment-api-hosting",
  },
  {
    id: "domain-web",
    projectId: "project-web",
    hostname: "example.com",
    sslExpiresAt: "2026-08-02",
    registrar: "Namecheap",
  },
];

let webPayments: PaymentItem[] = [
  {
    id: "payment-api-hosting",
    projectId: "project-api",
    serverId: "server-main",
    name: "API VPS",
    itemType: "hosting",
    dueDate: "2026-07-01",
    amount: 24,
    currency: "USD",
    provider: "Hetzner",
  },
  {
    id: "payment-worker-queue",
    projectId: "project-worker",
    serverId: "server-worker",
    name: "Queue add-on",
    itemType: "subscription",
    dueDate: "2026-06-20",
    amount: 12,
    currency: "USD",
    provider: "CloudAMQP",
  },
];

export async function listDomains(projectId?: string): Promise<DomainItem[]> {
  if (!isTauriRuntime()) {
    return webDomains
      .filter((domain) => !projectId || domain.projectId === projectId)
      .map((domain) => ({ ...domain }));
  }

  return invoke<DomainItem[]>("domains_list", { projectId: projectId ?? null });
}

export async function saveDomain(input: DomainItemInput): Promise<DomainItem> {
  if (!isTauriRuntime()) {
    const id = input.id?.trim() || createId("domain");
    const domain: DomainItem = {
      id,
      projectId: input.projectId,
      hostname: input.hostname.trim(),
      sslExpiresAt: cleanOptional(input.sslExpiresAt),
      registrar: cleanOptional(input.registrar),
      paymentItemId: cleanOptional(input.paymentItemId),
    };
    webDomains = [domain, ...webDomains.filter((item) => item.id !== id)];

    return { ...domain };
  }

  return invoke<DomainItem>("domain_save", { input });
}

export async function deleteDomain(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    webDomains = webDomains.filter((domain) => domain.id !== id);
    return;
  }

  return invoke<void>("domain_delete", { id });
}

export async function listPayments(projectId?: string): Promise<PaymentItem[]> {
  if (!isTauriRuntime()) {
    return webPayments
      .filter((payment) => !projectId || payment.projectId === projectId)
      .map((payment) => ({ ...payment }));
  }

  return invoke<PaymentItem[]>("payments_list", { projectId: projectId ?? null });
}

export async function savePayment(input: PaymentItemInput): Promise<PaymentItem> {
  if (!isTauriRuntime()) {
    const id = input.id?.trim() || createId("payment");
    const payment: PaymentItem = {
      id,
      projectId: cleanOptional(input.projectId),
      serverId: cleanOptional(input.serverId),
      name: input.name.trim(),
      itemType: input.itemType.trim(),
      dueDate: input.dueDate,
      amount: input.amount,
      currency: cleanOptional(input.currency),
      provider: cleanOptional(input.provider),
      notes: cleanOptional(input.notes),
    };
    webPayments = [payment, ...webPayments.filter((item) => item.id !== id)];

    return { ...payment };
  }

  return invoke<PaymentItem>("payment_save", { input });
}

export async function deletePayment(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    webPayments = webPayments.filter((payment) => payment.id !== id);
    webDomains = webDomains.map((domain) =>
      domain.paymentItemId === id ? { ...domain, paymentItemId: undefined } : domain,
    );
    return;
  }

  return invoke<void>("payment_delete", { id });
}

function createId(prefix: string) {
  if ("crypto" in window && "randomUUID" in window.crypto) {
    return `${prefix}-${window.crypto.randomUUID()}`;
  }

  return `${prefix}-${Date.now().toString(36)}`;
}

function cleanOptional(value?: string) {
  const cleaned = value?.trim();
  return cleaned ? cleaned : undefined;
}
