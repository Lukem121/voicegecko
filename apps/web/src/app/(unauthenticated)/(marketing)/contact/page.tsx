import SectionWrapper from '~/app/_landing/section-wrapper';

export default function ContactPage() {
  return (
    <SectionWrapper className="space-y-5 py-12">
      <h1 className="font-semibold text-4xl">Contact</h1>
      <p>For help with VoiceGecko, email <a className="underline" href="mailto:support@voicegecko.dev">support@voicegecko.dev</a>.</p>
      <p>Report bugs and request features on <a className="underline" href="https://github.com/Lukem121/voicegecko/issues">GitHub Issues</a>.</p>
    </SectionWrapper>
  );
}
