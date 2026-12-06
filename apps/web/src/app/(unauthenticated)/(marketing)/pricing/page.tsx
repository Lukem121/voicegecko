import { buttonVariants } from '@acme/ui/components/ui/button';
import type { Metadata } from 'next';
import Link from 'next/link';
import { HiCheck } from 'react-icons/hi';
import { SiGithub } from 'react-icons/si';
import SectionWrapper from '~/app/_landing/section-wrapper';

const repository = 'https://github.com/Lukem121/voicegecko';
const features = ['Unlimited dictation', 'Global keyboard shortcuts', 'Custom dictionary and dictation history'];

export const metadata: Metadata = {
  title: 'Pricing — VoiceGecko',
  description: 'The full VoiceGecko desktop app is free and open source. No account required.',
};

export default function PricingPage() {
  return (
    <SectionWrapper className="space-y-10 pb-14 pt-6 md:space-y-12 md:pb-16">
      <div className="relative isolate overflow-hidden rounded-3xl border border-border/70 bg-[#F9F8F6] p-6 sm:p-9 lg:p-12 dark:bg-zinc-900">
        <div aria-hidden className="pointer-events-none absolute inset-0 -z-10 bg-[radial-gradient(ellipse_at_80%_0%,rgba(111,166,70,0.2),transparent_65%)]" />
        <div className="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_minmax(0,0.85fr)] lg:gap-16">
          <div>
            <h1 className="text-balance font-hero font-semibold text-4xl tracking-[-0.055em] sm:text-5xl">
              VoiceGecko is free
            </h1>
            <p className="mt-4 max-w-md text-pretty text-muted-foreground">
              All desktop features are included. Dictate with local speech models without creating an account.
            </p>
            <a className="mt-6 inline-flex items-center gap-2 font-medium text-sm underline-offset-4 hover:underline" href={repository}>
              <SiGithub aria-hidden /> View the source on GitHub
            </a>
          </div>
          <section aria-labelledby="plan" className="rounded-2xl border border-primary/30 bg-card p-6 shadow-sm sm:p-7">
            <h2 className="font-semibold text-lg" id="plan">Desktop app</h2>
            <p className="mt-2 font-hero font-semibold text-5xl tracking-tight">$0</p>
            <ul className="my-6 space-y-3 text-sm">
              {features.map((feature) => (
                <li className="flex items-start gap-2.5" key={feature}>
                  <HiCheck aria-hidden className="mt-0.5 shrink-0 text-primary" /> {feature}
                </li>
              ))}
            </ul>
            <Link className={buttonVariants({ className: 'w-full', size: 'lg' })} href="/download">
              Download VoiceGecko
            </Link>
          </section>
        </div>
      </div>
      <section aria-labelledby="pricing-questions">
        <h2 className="font-hero font-semibold text-2xl tracking-tight" id="pricing-questions">Common questions</h2>
        <dl className="mt-4 grid gap-4 sm:grid-cols-2">
          <div className="rounded-xl border border-border/70 bg-card p-5">
            <dt className="font-semibold">Does VoiceGecko work offline?</dt>
            <dd className="mt-2 text-muted-foreground text-sm">Yes. Once your model is installed, speech recognition runs on your computer.</dd>
          </div>
          <div className="rounded-xl border border-border/70 bg-card p-5">
            <dt className="font-semibold">Where can I ask about an existing payment?</dt>
            <dd className="mt-2 text-muted-foreground text-sm"><Link className="text-foreground underline underline-offset-4" href="/contact">Contact support</Link> for help with an existing payment.</dd>
          </div>
        </dl>
      </section>
    </SectionWrapper>
  );
}
