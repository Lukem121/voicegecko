import SectionWrapper from '~/app/_landing/section-wrapper';

export default function TermsOfServicePage() {
  return (
    <SectionWrapper className="py-12">
      <article className="prose prose-neutral mx-auto dark:prose-invert">
        <h1>Terms of use</h1>
        <p>Social Freak Limited operates the VoiceGecko website. It is registered in England and Wales under company number 14659411.</p>

        <h2>Software license</h2>
        <p>VoiceGecko is free to use. The app and website source code are available under the <a href="https://github.com/Lukem121/voicegecko/blob/main/LICENSE">MIT license</a>. Third-party models and dependencies are subject to their own licenses.</p>

        <h2>Former hosted service</h2>
        <p>VoiceGecko no longer offers accounts or paid plans. The <a href="https://github.com/Lukem121/voicegecko/blob/fae8b00b/apps/web/src/app/(unauthenticated)/terms/terms-of-service/page.tsx">previous terms are available in the repository history</a> for reference.</p>

        <h2>Contact</h2>
        <p>Email <a href="mailto:legal@voicegecko.dev">legal@voicegecko.dev</a> for questions about these terms. See the <a href="/legal/privacy">privacy policy</a> for how VoiceGecko handles data.</p>
      </article>
    </SectionWrapper>
  );
}
