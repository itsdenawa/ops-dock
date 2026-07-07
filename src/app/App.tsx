import {
  keepPreviousData,
  useMutation,
  useQuery,
  useQueryClient,
} from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { getAppHealth } from "../shared/api/app";
import {
  deleteDomain,
  deletePayment,
  listDomains,
  listPayments,
  saveDomain,
  savePayment,
} from "../entities/billing/api/billingApi";
import type {
  DomainItemInput,
  PaymentItemInput,
} from "../entities/billing/model/types";
import {
  deleteProject,
  deleteServer,
  getLatestProjectHealth,
  listProjects,
  listServers,
  runAllProjectHealthChecks,
  runProjectHealthCheck,
  saveProject,
  saveServer,
} from "../entities/project/api/projectApi";
import type { Project, ProjectFilter } from "../entities/project/model/types";
import {
  acceptServerFingerprint,
  deleteCredentialRef,
  saveCredentialRef,
  testServerConnection,
} from "../entities/server/api/serverApi";
import type {
  Server,
  ServerConnectionTestResult,
} from "../entities/server/model/types";
import { ProjectFormModal } from "../features/project-form/ui/ProjectFormModal";
import { ServerFormModal } from "../features/server-form/ui/ServerFormModal";
import { FilesPage } from "../pages/files/ui/FilesPage";
import { ImportExportPage } from "../pages/import-export/ui/ImportExportPage";
import { ProjectsPage } from "../pages/projects/ui/ProjectsPage";
import { PresetsPage } from "../pages/presets/ui/PresetsPage";
import { ServersPage } from "../pages/servers/ui/ServersPage";
import { applyStoredSettings, SettingsPage } from "../pages/settings/ui/SettingsPage";
import { TerminalPage } from "../pages/terminal/ui/TerminalPage";
import { useUiStore } from "./model/uiStore";
import { AppShell } from "../widgets/app-shell/ui/AppShell";

type ProjectModalState =
  | { mode: "create"; project?: undefined }
  | { mode: "edit"; project: Project };

type ServerModalState =
  | { mode: "create"; server?: undefined }
  | { mode: "edit"; server: Server };

export function App() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState("");
  const [statusFilter, setStatusFilter] = useState("all");
  const [serverFilter, setServerFilter] = useState("all");
  const [tagFilter, setTagFilter] = useState("all");
  const [projectModal, setProjectModal] = useState<ProjectModalState | null>(null);
  const [serverModal, setServerModal] = useState<ServerModalState | null>(null);
  const [projectDeleteConfirm, setProjectDeleteConfirm] = useState(false);
  const [serverDeleteConfirm, setServerDeleteConfirm] = useState(false);
  const [selectedServerId, setSelectedServerId] = useState("");
  const [serverTestResult, setServerTestResult] =
    useState<ServerConnectionTestResult | null>(null);
  const activeScreen = useUiStore((state) => state.activeScreen);
  const selectedProjectId = useUiStore((state) => state.selectedProjectId);
  const setActiveScreen = useUiStore((state) => state.setActiveScreen);
  const setSelectedProjectId = useUiStore((state) => state.setSelectedProjectId);
  const filters = useMemo<ProjectFilter>(
    () => ({
      search: search.trim() || undefined,
      status: statusFilter === "all" ? undefined : statusFilter,
      serverId: serverFilter === "all" ? undefined : serverFilter,
      tag: tagFilter === "all" ? undefined : tagFilter,
    }),
    [search, serverFilter, statusFilter, tagFilter],
  );

  useEffect(() => {
    applyStoredSettings();
  }, []);

  const healthQuery = useQuery({
    queryKey: ["app-health"],
    queryFn: getAppHealth,
  });
  const allProjectsQuery = useQuery({
    queryKey: ["projects", "all"],
    queryFn: () => listProjects(),
  });
  const projectsQuery = useQuery({
    queryKey: ["projects", filters],
    queryFn: () => listProjects(filters),
    placeholderData: keepPreviousData,
  });
  const serversQuery = useQuery({
    queryKey: ["servers"],
    queryFn: listServers,
  });

  const allProjectItems = allProjectsQuery.data ?? [];
  const projectItems = projectsQuery.data ?? [];
  const serverItems = serversQuery.data ?? [];
  const selectedProject =
    projectItems.find((project) => project.id === selectedProjectId) ??
    projectItems[0];
  const selectedProjectServer = serverItems.find(
    (server) => server.id === selectedProject?.serverId,
  );
  const selectedServer =
    serverItems.find((server) => server.id === selectedServerId) ??
    serverItems[0];
  const allTags = useMemo(
    () =>
      Array.from(new Set(allProjectItems.flatMap((project) => project.tags))).sort(
        (left, right) => left.localeCompare(right),
      ),
    [allProjectItems],
  );
  const latestProjectHealthQuery = useQuery({
    queryKey: ["health", selectedProject?.id],
    queryFn: () => getLatestProjectHealth(selectedProject?.id ?? ""),
    enabled: Boolean(selectedProject?.id),
  });
  const domainsQuery = useQuery({
    queryKey: ["domains", selectedProject?.id],
    queryFn: () => listDomains(selectedProject?.id),
    enabled: Boolean(selectedProject?.id),
  });
  const paymentsQuery = useQuery({
    queryKey: ["payments", selectedProject?.id],
    queryFn: () => listPayments(selectedProject?.id),
    enabled: Boolean(selectedProject?.id),
  });

  const projectSaveMutation = useMutation({
    mutationFn: saveProject,
    onSuccess: (project) => {
      queryClient.invalidateQueries({ queryKey: ["projects"] });
      setSelectedProjectId(project.id);
      setProjectModal(null);
      setProjectDeleteConfirm(false);
    },
  });
  const projectDeleteMutation = useMutation({
    mutationFn: deleteProject,
    onSuccess: (_, deletedProjectId) => {
      queryClient.invalidateQueries({ queryKey: ["projects"] });
      const nextProject = allProjectItems.find(
        (project) => project.id !== deletedProjectId,
      );
      setSelectedProjectId(nextProject?.id ?? "");
      setProjectDeleteConfirm(false);
    },
  });
  const projectHealthMutation = useMutation({
    mutationFn: runProjectHealthCheck,
    onSuccess: (result) => {
      queryClient.setQueryData(["health", result.projectId], result);
      queryClient.invalidateQueries({ queryKey: ["projects"] });
      setSelectedProjectId(result.projectId);
    },
  });
  const allProjectHealthMutation = useMutation({
    mutationFn: runAllProjectHealthChecks,
    onSuccess: (results) => {
      for (const result of results) {
        queryClient.setQueryData(["health", result.projectId], result);
      }
      queryClient.invalidateQueries({ queryKey: ["projects"] });
    },
  });
  const serverSaveMutation = useMutation({
    mutationFn: saveServer,
    onSuccess: (server) => {
      queryClient.invalidateQueries({ queryKey: ["servers"] });
      setSelectedServerId(server.id);
      setServerModal(null);
      setServerDeleteConfirm(false);
    },
  });
  const serverDeleteMutation = useMutation({
    mutationFn: deleteServer,
    onSuccess: (_, deletedServerId) => {
      queryClient.invalidateQueries({ queryKey: ["servers"] });
      const nextServer = serverItems.find((server) => server.id !== deletedServerId);
      setSelectedServerId(nextServer?.id ?? "");
      setServerDeleteConfirm(false);
    },
  });
  const serverTestMutation = useMutation({
    mutationFn: testServerConnection,
    onSuccess: (result) => {
      setServerTestResult(result);
      queryClient.invalidateQueries({ queryKey: ["servers"] });
    },
  });
  const fingerprintAcceptMutation = useMutation({
    mutationFn: acceptServerFingerprint,
    onSuccess: (server) => {
      queryClient.invalidateQueries({ queryKey: ["servers"] });
      setSelectedServerId(server.id);
      setServerTestResult((result) =>
        result && result.serverId === server.id
          ? {
              ...result,
              status: result.authenticated ? "ok" : result.status,
              message: result.authenticated
                ? "SSH fingerprint was accepted and saved"
                : result.message,
              fingerprintStatus: "unchanged",
              storedFingerprint: server.fingerprint,
            }
          : result,
      );
    },
  });
  const credentialSaveMutation = useMutation({
    mutationFn: saveCredentialRef,
  });
  const credentialDeleteMutation = useMutation({
    mutationFn: deleteCredentialRef,
  });
  const domainSaveMutation = useMutation({
    mutationFn: saveDomain,
    onSuccess: (domain) => {
      queryClient.invalidateQueries({ queryKey: ["domains", domain.projectId] });
      queryClient.invalidateQueries({ queryKey: ["health", domain.projectId] });
    },
  });
  const domainDeleteMutation = useMutation({
    mutationFn: ({ id }: { id: string; projectId: string }) => deleteDomain(id),
    onSuccess: (_, deleted) => {
      queryClient.invalidateQueries({ queryKey: ["domains", deleted.projectId] });
      queryClient.invalidateQueries({ queryKey: ["health", deleted.projectId] });
    },
  });
  const paymentSaveMutation = useMutation({
    mutationFn: savePayment,
    onSuccess: (payment) => {
      queryClient.invalidateQueries({ queryKey: ["payments", payment.projectId] });
      queryClient.invalidateQueries({ queryKey: ["domains", payment.projectId] });
      queryClient.invalidateQueries({ queryKey: ["health", payment.projectId] });
    },
  });
  const paymentDeleteMutation = useMutation({
    mutationFn: ({ id }: { id: string; projectId: string }) => deletePayment(id),
    onSuccess: (_, deleted) => {
      queryClient.invalidateQueries({ queryKey: ["payments", deleted.projectId] });
      queryClient.invalidateQueries({ queryKey: ["domains", deleted.projectId] });
      queryClient.invalidateQueries({ queryKey: ["health", deleted.projectId] });
    },
  });

  useEffect(() => {
    if (
      projectItems.length > 0 &&
      !projectItems.some((project) => project.id === selectedProjectId)
    ) {
      setSelectedProjectId(projectItems[0].id);
      setProjectDeleteConfirm(false);
    }
  }, [projectItems, selectedProjectId, setSelectedProjectId]);

  useEffect(() => {
    if (
      serverItems.length > 0 &&
      !serverItems.some((server) => server.id === selectedServerId)
    ) {
      setSelectedServerId(serverItems[0].id);
      setServerDeleteConfirm(false);
    }
  }, [selectedServerId, serverItems]);

  const addLabel = activeScreen === "servers" ? "Add server" : "Add project";

  function refreshData() {
    queryClient.invalidateQueries({ queryKey: ["app-health"] });
    queryClient.invalidateQueries({ queryKey: ["projects"] });
    queryClient.invalidateQueries({ queryKey: ["servers"] });
  }

  function openCreateModal() {
    if (activeScreen === "servers") {
      serverSaveMutation.reset();
      serverDeleteMutation.reset();
      serverTestMutation.reset();
      fingerprintAcceptMutation.reset();
      credentialSaveMutation.reset();
      credentialDeleteMutation.reset();
      setServerModal({ mode: "create" });
      return;
    }

    projectSaveMutation.reset();
    projectDeleteMutation.reset();
    projectHealthMutation.reset();
    allProjectHealthMutation.reset();
    setProjectModal({ mode: "create" });
  }

  return (
    <AppShell
      activeScreen={activeScreen}
      addLabel={addLabel}
      health={healthQuery.data}
      onCreate={openCreateModal}
      onRefresh={refreshData}
      onScreenChange={setActiveScreen}
    >
      {activeScreen === "projects" ? (
        <ProjectsPage
          allProjectItems={allProjectItems}
          allTags={allTags}
          error={projectsQuery.error ?? allProjectsQuery.error}
          isLoading={projectsQuery.isLoading || allProjectsQuery.isLoading}
          onDeleteProject={(project) => projectDeleteMutation.mutate(project.id)}
          onEditProject={(project) => {
            projectSaveMutation.reset();
            projectDeleteMutation.reset();
            projectHealthMutation.reset();
            setProjectModal({ mode: "edit", project });
          }}
          onCheckProject={(project) => projectHealthMutation.mutate(project.id)}
          onCheckAllProjects={() => allProjectHealthMutation.mutate()}
          onDeleteDomain={(domain) =>
            domainDeleteMutation.mutate({
              id: domain.id,
              projectId: domain.projectId,
            })
          }
          onDeletePayment={(payment) =>
            paymentDeleteMutation.mutate({
              id: payment.id,
              projectId: payment.projectId ?? selectedProject?.id ?? "",
            })
          }
          onOpenFiles={(project) => {
            setSelectedProjectId(project.id);
            setActiveScreen("files");
          }}
          onOpenShell={(project) => {
            setSelectedProjectId(project.id);
            setActiveScreen("terminal");
          }}
          onSelectProject={(projectId) => {
            setSelectedProjectId(projectId);
            setProjectDeleteConfirm(false);
            projectDeleteMutation.reset();
            projectHealthMutation.reset();
            allProjectHealthMutation.reset();
          }}
          onSaveDomain={(input: DomainItemInput) => domainSaveMutation.mutate(input)}
          onSavePayment={(input: PaymentItemInput) => paymentSaveMutation.mutate(input)}
          onSearchChange={setSearch}
          onServerFilterChange={setServerFilter}
          onStatusFilterChange={setStatusFilter}
          onTagFilterChange={setTagFilter}
          projectDeleteConfirm={projectDeleteConfirm}
          projectDeleteError={projectDeleteMutation.error}
          projectDeletePending={projectDeleteMutation.isPending}
          projectHealthError={projectHealthMutation.error}
          projectHealthPending={projectHealthMutation.isPending}
          projectHealthAllPending={allProjectHealthMutation.isPending}
          projectHealthAllError={allProjectHealthMutation.error}
          projectHealthResult={latestProjectHealthQuery.data ?? null}
          domainItems={domainsQuery.data ?? []}
          domainError={domainsQuery.error ?? domainSaveMutation.error ?? domainDeleteMutation.error}
          domainPending={
            domainsQuery.isLoading ||
            domainSaveMutation.isPending ||
            domainDeleteMutation.isPending
          }
          paymentItems={paymentsQuery.data ?? []}
          paymentError={
            paymentsQuery.error ?? paymentSaveMutation.error ?? paymentDeleteMutation.error
          }
          paymentPending={
            paymentsQuery.isLoading ||
            paymentSaveMutation.isPending ||
            paymentDeleteMutation.isPending
          }
          projectItems={projectItems}
          search={search}
          selectedProject={selectedProject}
          selectedServer={selectedProjectServer}
          serverFilter={serverFilter}
          serverItems={serverItems}
          statusFilter={statusFilter}
          tagFilter={tagFilter}
          toggleDeleteConfirm={() =>
            setProjectDeleteConfirm((isConfirming) => !isConfirming)
          }
        />
      ) : activeScreen === "servers" ? (
        <ServersPage
          error={serversQuery.error}
          isLoading={serversQuery.isLoading}
          onDeleteServer={(server) => serverDeleteMutation.mutate(server.id)}
          onEditServer={(server) => {
            serverSaveMutation.reset();
            serverDeleteMutation.reset();
            serverTestMutation.reset();
            fingerprintAcceptMutation.reset();
            credentialSaveMutation.reset();
            credentialDeleteMutation.reset();
            setServerModal({ mode: "edit", server });
          }}
          onSelectServer={(serverId) => {
            setSelectedServerId(serverId);
            setServerDeleteConfirm(false);
            serverDeleteMutation.reset();
            serverTestMutation.reset();
            fingerprintAcceptMutation.reset();
            credentialSaveMutation.reset();
            credentialDeleteMutation.reset();
            setServerTestResult(null);
          }}
          onDeleteCredential={(credentialRef) =>
            credentialDeleteMutation.mutate(credentialRef)
          }
          onSaveCredential={(credentialRef, secret) =>
            credentialSaveMutation.mutate({ credentialRef, secret })
          }
          onTestServer={(server) => serverTestMutation.mutate(server.id)}
          onAcceptFingerprint={(server, fingerprint) =>
            fingerprintAcceptMutation.mutate({
              serverId: server.id,
              fingerprint,
            })
          }
          projectItems={allProjectItems}
          selectedServer={selectedServer}
          credentialDeleteError={credentialDeleteMutation.error}
          credentialDeletePending={credentialDeleteMutation.isPending}
          credentialSaveError={credentialSaveMutation.error}
          credentialSavePending={credentialSaveMutation.isPending}
          serverDeleteConfirm={serverDeleteConfirm}
          serverDeleteError={serverDeleteMutation.error}
          serverDeletePending={serverDeleteMutation.isPending}
          fingerprintAcceptError={fingerprintAcceptMutation.error}
          fingerprintAcceptPending={fingerprintAcceptMutation.isPending}
          serverItems={serverItems}
          serverTestError={serverTestMutation.error}
          serverTestPending={serverTestMutation.isPending}
          serverTestResult={serverTestResult}
          toggleDeleteConfirm={() =>
            setServerDeleteConfirm((isConfirming) => !isConfirming)
          }
        />
      ) : activeScreen === "files" ? (
        <FilesPage
          onProjectChange={setSelectedProjectId}
          projectItems={allProjectItems}
          selectedProjectId={selectedProjectId}
        />
      ) : activeScreen === "terminal" ? (
        <TerminalPage
          onProjectChange={setSelectedProjectId}
          projectItems={allProjectItems}
          selectedProjectId={selectedProjectId}
        />
      ) : activeScreen === "presets" ? (
        <PresetsPage
          onProjectChange={setSelectedProjectId}
          projectItems={allProjectItems}
          selectedProjectId={selectedProjectId}
        />
      ) : activeScreen === "imports" ? (
        <ImportExportPage />
      ) : activeScreen === "settings" ? (
        <SettingsPage />
      ) : (
        null
      )}

      {projectModal && (
        <ProjectFormModal
          error={projectSaveMutation.error}
          isSaving={projectSaveMutation.isPending}
          mode={projectModal.mode}
          onClose={() => setProjectModal(null)}
          onSubmit={(input) => projectSaveMutation.mutate(input)}
          project={projectModal.project}
          serverItems={serverItems}
        />
      )}

      {serverModal && (
        <ServerFormModal
          error={serverSaveMutation.error}
          isSaving={serverSaveMutation.isPending}
          mode={serverModal.mode}
          onClose={() => setServerModal(null)}
          onSubmit={(input) => serverSaveMutation.mutate(input)}
          server={serverModal.server}
        />
      )}
    </AppShell>
  );
}
