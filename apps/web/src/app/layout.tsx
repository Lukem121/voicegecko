import { Toaster } from '@acme/ui/components/ui/sonner';
import { ThemeProvider } from '@acme/ui/components/ui/theme';
import { cn } from '@acme/ui/lib/utils';
import type { Metadata, Viewport } from 'next';
import { plusJakartaSans, roobert } from './fonts';

import '@acme/ui/globals.css';

export const metadata: Metadata = {
  metadataBase: new URL('https://www.voicegecko.dev'),
  title: 'VoiceGecko | Free Open Source Local Voice-to-Text',
  description:
    'Free and open source desktop dictation. Speech runs 100% locally — transcripts stay on your device. Press a shortcut, speak, and get accurate text on your clipboard.',
  openGraph: {
    title: 'VoiceGecko | Free Open Source Local Voice-to-Text',
    description:
      'Free and open source desktop dictation. Speech runs 100% locally — transcripts stay on your device. Press a shortcut, speak, and get accurate text on your clipboard.',
    url: 'https://www.voicegecko.dev',
    siteName: 'VoiceGecko',
    images: [
      {
        url: 'https://www.voicegecko.dev/opengraph-image.jpg', // update with your OG image
        width: 1200,
        height: 630,
        alt: 'VoiceGecko App Preview',
      },
    ],
    locale: 'en_US',
    type: 'website',
  },
  twitter: {
    card: 'summary_large_image',
    site: '@VoiceGeckoAI',
    creator: '@VoiceGeckoAI',
    title: 'VoiceGecko | Free Open Source Local Voice-to-Text',
    description:
      'Free and open source desktop dictation. Speech runs 100% locally — transcripts stay on your device.',
    images: ['https://www.voicegecko.dev/opengraph-image.jpg'], // update with your image
  },
};

export const viewport: Viewport = {
  themeColor: [
    { media: '(prefers-color-scheme: light)', color: 'white' },
    { media: '(prefers-color-scheme: dark)', color: 'black' },
  ],
};

export default function RootLayout(props: { children: React.ReactNode }) {
  return (
    <html lang="en" suppressHydrationWarning>
      <body
        className={cn(
          'min-h-screen bg-background font-sans text-foreground antialiased',
          plusJakartaSans.variable,
          roobert.variable
        )}
      >
        <ThemeProvider attribute="class" defaultTheme="system" enableSystem>
          {props.children}
          <Toaster />
        </ThemeProvider>
      </body>
    </html>
  );
}
