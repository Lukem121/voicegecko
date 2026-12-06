import { buttonVariants } from '@acme/ui/components/ui/button';
import Link from 'next/link';
import SectionWrapper from '~/app/_landing/section-wrapper';

export default function PricingPage() {
  return (
    <SectionWrapper className="space-y-5 py-12 text-center">
      <h1 className="font-semibold text-4xl">VoiceGecko is free</h1>
      <p>Desktop dictation is open source and works without an account.</p>
      <Link className={buttonVariants()} href="/download">Download VoiceGecko</Link>
    </SectionWrapper>
  );
}
