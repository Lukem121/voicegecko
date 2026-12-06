import { buttonVariants } from '@acme/ui/components/ui/button';
import type { Metadata } from 'next';
import Image from 'next/image';
import geckoWithMicrophone from 'public/assets/images/geckos/gecko-laptop-w-mic.png';
import { FaWindows } from 'react-icons/fa';
import { HiArrowRight } from 'react-icons/hi';
import SectionWrapper from '~/app/_landing/section-wrapper';

const releases = 'https://github.com/Lukem121/voicegecko-releases/releases';
const installer = `${releases}/download/app-v2.0.5-full/Voice.Gecko_2.0.5_x64_en-US.msi`;

export const metadata: Metadata = {
  title: 'Download VoiceGecko for Windows',
  description: 'Install free, open-source dictation for Windows. The full installer includes a local speech model.',
};

const setupSteps = [
  { title: 'Run the installer', description: 'Open the downloaded MSI and follow the Windows setup prompts.' },
  { title: 'Open VoiceGecko', description: 'Launch it from the Start menu and choose your microphone.' },
  { title: 'Start dictating', description: 'Click the mic or press Ctrl+Shift+Z. Press the shortcut again to finish.' },
];

export default function DownloadPage() {
  return (
    <SectionWrapper className="space-y-10 pb-14 pt-6 md:space-y-12 md:pb-16">
      <div className="relative isolate grid items-center gap-8 overflow-hidden rounded-3xl border border-border/70 bg-[#F9F8F6] p-6 sm:p-9 lg:grid-cols-[minmax(0,0.95fr)_minmax(0,1.05fr)] lg:gap-10 lg:p-12 dark:bg-zinc-900">
        <div aria-hidden className="pointer-events-none absolute inset-0 -z-10 bg-[radial-gradient(ellipse_at_80%_15%,rgba(111,166,70,0.24),transparent_65%)]" />
        <div>
          <h1 className="text-balance font-hero font-semibold text-4xl tracking-[-0.055em] sm:text-5xl">
            Download VoiceGecko
          </h1>
          <p className="mt-4 max-w-md text-pretty text-muted-foreground">
            Install free, open-source dictation for Windows. The full installer includes a speech model so you can dictate locally right away.
          </p>
          <div className="mt-7 flex flex-wrap items-center gap-x-5 gap-y-4">
            <a className={buttonVariants({ size: 'lg' })} href={installer} id="windows-installer">
              <FaWindows aria-hidden />
              Download for Windows
            </a>
            <a className="inline-flex items-center gap-1.5 text-muted-foreground text-sm underline-offset-4 hover:text-foreground hover:underline" href={releases}>
              All releases <HiArrowRight aria-hidden />
            </a>
          </div>
          <p className="mt-3 text-muted-foreground text-sm">Windows x64 · MSI installer</p>
        </div>
        <Image
          alt=""
          className="mx-auto h-auto w-2/3 max-w-72 drop-shadow-xl lg:w-full"
          priority
          src={geckoWithMicrophone}
        />
      </div>
      <section aria-labelledby="install-steps">
        <h2 className="font-hero font-semibold text-2xl tracking-tight" id="install-steps">Install and start dictating</h2>
        <ol className="mt-4 grid gap-4 md:grid-cols-3">
          {setupSteps.map(({ title, description }) => (
            <li className="rounded-xl border border-border/70 bg-card p-5" key={title}>
              <h3 className="font-semibold">{title}</h3>
              <p className="mt-2 text-muted-foreground text-sm">{description}</p>
            </li>
          ))}
        </ol>
      </section>
    </SectionWrapper>
  );
}
