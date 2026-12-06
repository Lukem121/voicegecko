import SectionWrapper from '~/app/_landing/section-wrapper';

export default function SecurityPolicyPage() {
  return (
    <SectionWrapper className="py-12">
      <article className="prose prose-neutral mx-auto dark:prose-invert">
        <h1>Security policy</h1>

        <h2>Local dictation</h2>
        <p>VoiceGecko runs speech recognition on your computer. Local dictation history and settings are protected by your device and Windows account. Anyone with access to your unlocked profile may be able to read that local data.</p>

        <h2>Downloads and updates</h2>
        <p>Download VoiceGecko from the <a href="/download">official download page</a> or the <a href="https://github.com/Lukem121/voicegecko-releases/releases">GitHub releases</a> repository. The desktop updater verifies signed update packages.</p>

        <h2>Report a vulnerability</h2>
        <p>Email <a href="mailto:security@voicegecko.dev">security@voicegecko.dev</a> privately with the affected version, impact, and steps to reproduce. See the <a href="https://github.com/Lukem121/voicegecko/blob/main/SECURITY.md">repository security policy</a> for more information.</p>
      </article>
    </SectionWrapper>
  );
}
