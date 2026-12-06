import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'Terms of Service | Voice Gecko',
  description:
    'Voice Gecko Terms of Service governing the use of our websites, apps, APIs, and related services.',
};

export default function TermsOfServicePage() {
  return (
    <main className="mx-auto max-w-6xl p-6">
      <div className="lg:flex lg:gap-8">
        <aside className="sticky top-24 hidden h-fit w-64 shrink-0 lg:block">
          <nav aria-label="Table of contents">
            <h2 className="sr-only">On this page</h2>
            <ul className="space-y-2 text-sm">
              <li>
                <a href="#what-voice-gecko-does">1) What Voice Gecko does</a>
              </li>
              <li>
                <a href="#who-can-use-voice-gecko">
                  2) Who can use Voice Gecko
                </a>
              </li>
              <li>
                <a href="#subscriptions-billing-and-taxes">
                  3) Free use, optional Support, billing and taxes
                </a>
              </li>
              <li>
                <a href="#acceptable-use">4) Acceptable use</a>
              </li>
              <li>
                <a href="#your-content-and-our-rights">
                  5) Your content &amp; our rights
                </a>
              </li>
              <li>
                <a href="#our-intellectual-property">
                  6) Our intellectual property
                </a>
              </li>
              <li>
                <a href="#third-party-services">7) Third-party services</a>
              </li>
              <li>
                <a href="#service-availability-changes-support">
                  8) Availability, changes &amp; support
                </a>
              </li>
              <li>
                <a href="#suspension-and-termination">
                  9) Suspension and termination
                </a>
              </li>
              <li>
                <a href="#legal-notices-content-and-ip">
                  10) Legal notices (content &amp; IP)
                </a>
              </li>
              <li>
                <a href="#feedback">11) Feedback</a>
              </li>
              <li>
                <a href="#publicity">12) Publicity</a>
              </li>
              <li>
                <a href="#data-protection-summary">
                  13) Data protection (summary)
                </a>
              </li>
              <li>
                <a href="#warranties-and-disclaimers">
                  14) Warranties and disclaimers
                </a>
              </li>
              <li>
                <a href="#limitation-of-liability">
                  15) Limitation of liability
                </a>
              </li>
              <li>
                <a href="#indemnity">16) Indemnity</a>
              </li>
              <li>
                <a href="#export-controls-and-sanctions">
                  17) Export controls and sanctions
                </a>
              </li>
              <li>
                <a href="#force-majeure">18) Force majeure</a>
              </li>
              <li>
                <a href="#changes-to-these-terms">19) Changes to these Terms</a>
              </li>
              <li>
                <a href="#assignment">20) Assignment</a>
              </li>
              <li>
                <a href="#severability-and-no-waiver">
                  21) Severability and no waiver
                </a>
              </li>
              <li>
                <a href="#governing-law-and-venue">
                  22) Governing law and venue
                </a>
              </li>
              <li>
                <a href="#contact-us">23) Contact us</a>
              </li>
            </ul>
          </nav>
        </aside>
        <article className="prose prose-neutral dark:prose-invert">
          <header>
            <h1>Voice Gecko — Terms of Service</h1>
        <p className="my-4 rounded-md border p-4 text-sm">
          The current desktop release runs locally without an account. References
          to accounts and subscriptions below apply to the legacy hosted service.
          For help with a legacy account, contact support@voicegecko.dev.
        </p>
            <p>
              <strong>Effective date:</strong>{' '}
              <time dateTime="2026-08-08">8 August 2026</time>
            </p>
            <p>
              <strong>Who we are:</strong> Social Freak Limited, trading as
              “Voice Gecko” (“Voice Gecko”, “we”, “us”, “our”). Registered in
              England &amp; Wales. Company number: 14659411..
            </p>
          </header>

          <p>
            These Terms of Service (“Terms”) are a contract between you and
            Social Freak Limited (trading as Voice Gecko). They govern your
            access to and use of our websites, apps, APIs and related services
            (the “Service”). By creating an account, subscribing, or using the
            Service, you agree to these Terms. If you don’t agree, do not use
            the Service.
          </p>
          <p>
            Nothing in these Terms affects your statutory rights (for example,
            under UK consumer law).
          </p>

          <section className="scroll-mt-28" id="what-voice-gecko-does">
            <h2>1) What Voice Gecko does</h2>
            <p>
              Voice Gecko converts audio into text dictations on your device
              using local speech models, and provides tools to manage those
              dictations locally. By default, transcripts and dictionary words
              stay on your computer and are not uploaded to Voice Gecko servers.
              Optional Support accounts store billing and account identifiers
              only — not your dictation content.
            </p>
            <p>
              A separate Privacy Policy explains how we handle personal data (UK
              GDPR). Until that’s published, the Security Policy on our site
              describes our technical approach to protecting data.
            </p>
          </section>

          <section className="scroll-mt-28" id="contact-us">
            <h2>23) Contact us</h2>
            <ul>
              <li>Support: support@voicegecko.dev</li>
              <li>Legal: legal@voicegecko.dev</li>
              <li>Privacy (data rights): privacy@voicegecko.dev</li>
              <li>Security: security@voicegecko.dev</li>
            </ul>
          </section>

          <section className="scroll-mt-28" id="governing-law-and-venue">
            <h2>22) Governing law and venue</h2>
            <p>
              These Terms and any dispute or claim (contractual or
              non-contractual) are governed by the laws of England and Wales.
              You and we submit to the exclusive jurisdiction of the courts of
              England and Wales. If you’re a consumer resident outside the UK,
              you may also have the right to bring proceedings in your local
              courts under mandatory local law.
            </p>
          </section>

          <section className="scroll-mt-28" id="severability-and-no-waiver">
            <h2>21) Severability and no waiver</h2>
            <p>
              If a part of these Terms is invalid or unenforceable, the rest
              remains in effect. Our failure to enforce a term isn’t a waiver of
              our rights.
            </p>
          </section>

          <section className="scroll-mt-28" id="assignment">
            <h2>20) Assignment</h2>
            <p>
              You may not assign or transfer these Terms without our written
              consent. We may assign or transfer them (for example, in a merger,
              acquisition, or sale of assets).
            </p>
          </section>

          <section className="scroll-mt-28" id="changes-to-these-terms">
            <h2>19) Changes to these Terms</h2>
            <p>
              We may update these Terms from time to time. If we make material
              changes, we’ll post the new Terms and update the “Effective date.”
              Changes take effect when posted (or on a stated future date). If
              you continue using the Service after changes take effect, you
              agree to the updated Terms.
            </p>
          </section>

          <section className="scroll-mt-28" id="force-majeure">
            <h2>18) Force majeure</h2>
            <p>
              We aren’t responsible for failure or delay caused by events beyond
              our reasonable control (for example, internet/provider outages,
              DDoS, power failures, natural disasters, war, strikes, new
              regulations).
            </p>
          </section>

          <section className="scroll-mt-28" id="export-controls-and-sanctions">
            <h2>17) Export controls and sanctions</h2>
            <p>
              You must comply with applicable export control and sanctions laws.
              You may not use the Service if you are subject to UK, EU, US or
              other relevant sanctions.
            </p>
          </section>

          <section className="scroll-mt-28" id="indemnity">
            <h2>16) Indemnity</h2>
            <p>
              You agree to indemnify and hold harmless Voice Gecko, its
              directors, employees and contractors from claims and costs
              (including reasonable legal fees) arising from: (a) your User
              Content; (b) your use of the Service; or (c) your breach of these
              Terms or applicable law.
            </p>
          </section>

          <section className="scroll-mt-28" id="limitation-of-liability">
            <h2>15) Limitation of liability</h2>
            <p>To the extent permitted by law:</p>
            <ul>
              <li>
                We are not liable for indirect, incidental, special or
                consequential losses (including lost profits, revenues, data or
                goodwill).
              </li>
              <li>
                Our total liability for all claims in any 12-month period is
                limited to the fees you paid to us for the Service in that
                period.
              </li>
              <li>
                We do not exclude or limit liability where the law does not
                allow it (for example, death or personal injury caused by
                negligence, or fraud).
              </li>
            </ul>
          </section>

          <section className="scroll-mt-28" id="warranties-and-disclaimers">
            <h2>14) Warranties and disclaimers</h2>
            <p>
              The Service is provided “as is” and “as available.” We don’t make
              promises about specific results, error-free operation, or that the
              Service will always be secure or available. We disclaim all
              implied warranties (merchantability, fitness for purpose,
              non-infringement) to the fullest extent permitted by law.
            </p>
          </section>

          <section className="scroll-mt-28" id="data-protection-summary">
            <h2>13) Data protection (summary)</h2>
            <p>We’re a UK company and follow UK GDPR. We act as:</p>
            <ul>
              <li>
                a controller for account, billing, support, and optional
                analytics related to the hosted website and Support product, and
              </li>
              <li>
                not a processor of desktop dictation text or dictionary words —
                those stay on your device and are not uploaded to our servers.
              </li>
            </ul>
            <p>
              We use reputable providers and encrypt data in transit and at
              rest. See our Security Policy for technical controls. A full
              Privacy Policy will explain your rights (access, deletion,
              portability) and how to exercise them via privacy@voicegecko.dev.
            </p>
          </section>

          <section className="scroll-mt-28" id="publicity">
            <h2>12) Publicity</h2>
            <p>
              Unless you tell us not to, you allow us to use your name and logo
              to identify you as a customer on our website and marketing
              materials. You can opt out by emailing legal@voicegecko.dev.
            </p>
          </section>

          <section className="scroll-mt-28" id="feedback">
            <h2>11) Feedback</h2>
            <p>
              If you send us ideas or suggestions, you agree we can use them
              without restriction or payment.
            </p>
          </section>

          <section className="scroll-mt-28" id="legal-notices-content-and-ip">
            <h2>10) Legal notices about content and IP</h2>
            <p>
              If you believe content on the Service infringes your rights, email
              legal@voicegecko.dev with:
            </p>
            <ul>
              <li>your name and contact details;</li>
              <li>
                a description of the work or right you believe is infringed;
              </li>
              <li>where the content is located;</li>
              <li>
                a statement that you have a good-faith belief the use is
                unauthorised; and
              </li>
              <li>
                a statement that the information in your notice is accurate.
              </li>
            </ul>
            <p>
              We’ll review and act at our discretion, which may include removing
              content or restricting accounts.
            </p>
          </section>

          <section className="scroll-mt-28" id="suspension-and-termination">
            <h2>9) Suspension and termination</h2>
            <p>We may suspend or terminate your account immediately if:</p>
            <ul>
              <li>you breach these Terms;</li>
              <li>you don’t pay fees on time;</li>
              <li>your use creates legal, security or operational risk; or</li>
              <li>we are required to by law or by a court/authority.</li>
            </ul>
            <p>
              If your account is terminated, your right to use the Service ends.
              We may delete your User Content in line with our retention
              practices, subject to legal requirements. You can cancel at any
              time to stop future renewals (no refunds for the current period).
            </p>
          </section>

          <section
            className="scroll-mt-28"
            id="service-availability-changes-support"
          >
            <h2>8) Service availability, changes and support</h2>
            <p>
              <strong>Availability.</strong> We aim to keep the Service
              available, but no specific uptime is promised. Outages and
              maintenance happen. Keep your own backups of important data.
            </p>
            <p>
              <strong>Changes.</strong> We may add, change, or remove features,
              or offer beta/early access features that may be unstable. We may
              discontinue parts of the Service.
            </p>
            <p>
              <strong>Support.</strong> When you contact support, you allow us
              to access your account if necessary to help you. Ask us if you
              want help without account access and we’ll try to accommodate.
            </p>
            <p>
              <strong>Safety.</strong> We may monitor for abuse and security
              issues and take steps to protect the Service and users.
            </p>
          </section>

          <section className="scroll-mt-28" id="third-party-services">
            <h2>7) Third-party services</h2>
            <p>
              You can choose to connect third-party apps or services. If you do,
              you allow us to share the data needed to make that integration
              work. Their use of your data is governed by their terms and
              privacy policies, not ours. We’re not responsible for third-party
              services.
            </p>
            <p>
              We also use reputable cloud and SaaS providers (for example,
              hosting and payments). Providers may change over time.
            </p>
          </section>

          <section className="scroll-mt-28" id="our-intellectual-property">
            <h2>6) Our intellectual property</h2>
            <p>
              Everything we create or provide—software, website, designs,
              documentation, trademarks and logos (“Our Content”)—is owned by us
              or our licensors. We grant you a limited, revocable,
              non-transferable licence to use Our Content solely to access and
              use the Service under these Terms. You may not use our branding
              without written permission.
            </p>
            <p>
              If we provide downloadable tools or SDKs for the Service, you may
              use them while you comply with these Terms. Separately, open-source
              components of Voice Gecko are licensed under MIT (see the project
              LICENSE).
            </p>
          </section>

          <section className="scroll-mt-28" id="your-content-and-our-rights">
            <h2>5) Your content and our rights to operate the Service</h2>
            <h3>5.1 Ownership</h3>
            <p>
              You own the content you create with Voice Gecko, including
              dictation text and dictionary words stored on your device
              (“User Content”). Desktop User Content stays on your computer and
              is not uploaded to Voice Gecko servers. If you contact support or
              send optional feedback, you may choose to share limited
              information with us.
            </p>
            <h3>5.2 Licence to run the Service</h3>
            <p>
              For User Content that remains on your device, no licence to Voice
              Gecko is required. If you voluntarily send us content (for
              example feedback or support attachments), you grant us a
              worldwide, non-exclusive, royalty-free licence to host, process,
              transmit, display and back up that material only as needed to
              provide, maintain, protect and improve the Service.
            </p>
            <h3>5.3 Analytics and improvements</h3>
            <p>
              We may use aggregated or de-identified data from your use (not
              identifiable to you) to operate, analyse, and improve the Service,
              including quality, performance and features.
            </p>
            <h3>5.4 AI/ML</h3>
            <p>
              We do not use your User Content to train generalised AI models
              without your explicit opt-in.
            </p>
            <h3>5.5 Your responsibilities</h3>
            <p>
              You are responsible for the legality of your User Content (e.g.,
              you have consent to record; you’re not creating infringing
              materials). If we receive a credible complaint about content you
              voluntarily shared with us, we may remove or refuse to process it,
              or restrict access where required.
            </p>
          </section>

          <section className="scroll-mt-28" id="acceptable-use">
            <h2>4) What you can and can’t do (acceptable use)</h2>
            <p>You agree not to:</p>
            <ul>
              <li>
                Break the law, infringe IP rights, or violate others’ privacy.
              </li>
              <li>Upload illegal, harmful, or abusive content.</li>
              <li>
                Reverse engineer, decompile, or attempt to access the Service’s
                source code except where allowed by law.
              </li>
              <li>
                Bypass security or access controls, interfere with the Service,
                or introduce malware.
              </li>
              <li>
                Scrape, crawl, or harvest data except via our documented API and
                rate limits.
              </li>
              <li>
                Misrepresent your identity or affiliation with Voice Gecko.
              </li>
              <li>
                Use the Service for high-risk activities where failure could
                lead to death, personal injury, or severe environmental damage.
              </li>
            </ul>
            <p>
              We may throttle, suspend, or terminate accounts that harm the
              Service or other users.
            </p>
          </section>

          <section
            className="scroll-mt-28"
            id="subscriptions-billing-and-taxes"
          >
            <h2>3) Free use, optional Support, billing and taxes</h2>
            <p>
              <strong>Free &amp; open source.</strong> Voice Gecko is free to
              use with the full product and no usage caps. The software is
              offered under the MIT license. Paying is never required to use the
              hosted Service’s core features.
            </p>
            <p>
              <strong>Optional Support.</strong> You may choose an optional
              Support contribution (currently billed monthly via our payment
              processor). Support is a voluntary way to fund development. Free
              and Support provide the same product features.
            </p>
            <p>
              <strong>Auto-renewal.</strong> If you start Support, it renews
              automatically at the end of each billing period unless you cancel
              before renewal. You authorise us (or our payment processor) to take
              payment using your chosen method. You can cancel Support anytime
              from your account billing settings; canceling does not remove access
              to the free product.
            </p>
            <p>
              <strong>Billing issues &amp; refunds.</strong> Support is a
              voluntary contribution. Fees are generally non-refundable except
              where the law requires otherwise. If something went wrong with
              billing, contact support@voicegecko.dev and we will make it right
              where appropriate.
            </p>
            <p>
              <strong>Price changes.</strong> We may change Support pricing.
              We’ll give you at least 30 days’ notice before your next renewal.
              If you keep Support after the change takes effect, you accept the
              new price. You may cancel before renewal if you do not agree.
            </p>
            <p>
              <strong>Taxes.</strong> Fees are exclusive of VAT and other taxes.
              We’ll add and collect taxes where required.
            </p>
            <p>
              <strong>Your details.</strong> If you pay for Support, you must
              keep your billing details accurate and current. Failure to pay may
              end Support; you retain access to the free product.
            </p>
            <p>
              <strong>UK/EU consumers:</strong> you may have a 14-day right to
              cancel certain online purchases. Because Support is a digital
              contribution processed immediately, we ask for your express consent
              to start now. By doing so you may lose the right to change your mind
              for the current period under those rules. You can still cancel
              future renewals at any time before renewal.
            </p>
          </section>

          <section className="scroll-mt-28" id="who-can-use-voice-gecko">
            <h2>2) Who can use Voice Gecko</h2>
            <p>
              <strong>Age.</strong> You must be 16+.
            </p>
            <p>
              <strong>Account info.</strong> Provide accurate information and
              keep it up to date.
            </p>
            <p>
              <strong>Your security.</strong> Keep your password safe. You’re
              responsible for activity on your account. Tell us quickly at
              support@voicegecko.dev if you suspect unauthorised access.
            </p>
            <p>
              <strong>Human sign-up.</strong> No bots or automated sign-ups.
            </p>
            <p>
              <strong>Lawful use only.</strong> You’re responsible for complying
              with laws that apply to your use (e.g., copyright, recording
              consent, data protection).
            </p>
            <p>
              If you’re using the Service for a company, you confirm you have
              authority to bind that company. “You” then means that company.
            </p>
          </section>
        </article>
      </div>
    </main>
  );
}
