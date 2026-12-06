import { createRootRoute, Outlet } from '@tanstack/react-router';
import { Toaster } from 'sonner';

import { TrayProvider } from '~/components/tray-provider';
import { VersionDisplay } from '~/components/version-display';

export const Route = createRootRoute({
  component: RouteLayout,
});

function RouteLayout() {
  return (
    <TrayProvider>
      <Outlet />
      <VersionDisplay />
      <Toaster closeButton position="top-right" richColors />
    </TrayProvider>
  );
}
