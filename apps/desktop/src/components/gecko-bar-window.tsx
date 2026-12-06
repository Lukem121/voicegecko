import { log } from '@acme/observability/log';
import { useEffect, useState } from 'react';
import { initializeGeckoBarDictationBridge } from '~/lib/dictation-event-bridge';
import { GeckoBarApp } from './gecko-bar/gecko-bar-app';

export function GeckoBarWindow() {
  const [initialized, setInitialized] = useState(false);
  useEffect(() => {
    void initializeGeckoBarDictationBridge()
      .catch((error) => log.warn(error, '[GeckoBar] Dictation bridge initialization failed'))
      .finally(() => setInitialized(true));
  }, []);
  return initialized ? <GeckoBarApp /> : null;
}
