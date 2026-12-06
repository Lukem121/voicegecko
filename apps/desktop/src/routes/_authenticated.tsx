import { SidebarInset, SidebarProvider } from '@acme/ui/components/ui/sidebar';
import { createFileRoute, Outlet, redirect } from '@tanstack/react-router';

import { AppSidebar } from '~/components/app-sidebar';
import { TitleBar } from '~/components/custom-title-bar';
import { useSettingsStore } from '~/stores/settings.store';

export const Route = createFileRoute('/_authenticated')({
  beforeLoad: async () => {
    const settings = useSettingsStore.getState();
    if (!settings.isInitialized) {
      await settings.initialize();
    }
    if (!useSettingsStore.getState().settings.onboarding.completed) {
      throw redirect({ to: '/onboarding' });
    }
  },
  component: LocalLayout,
});

function LocalLayout() {
  return (
    <SidebarProvider>
      <TitleBar />
      <AppSidebar />
      <SidebarInset className="!ml-0 !shadow-none pt-8">
        <div className="flex flex-1 flex-col gap-4 p-4"><Outlet /></div>
      </SidebarInset>
    </SidebarProvider>
  );
}
