import { useEffect, useState } from "react";

import type { AppSettings } from "../types";
import { ClockIcon, CopyIcon, ShieldIcon, SunIcon, ZapIcon } from "./icons";

const OB_STEPS = 5;
const OB_DEMO_TEXT = "RYZ ClipSync — this snippet is now in your history.";

interface OnboardingProps {
  show: boolean;
  settings: AppSettings;
  autoStartup: boolean;
  onCopyDemo: () => Promise<boolean>;
  onFinish: (autoStartup: boolean, skipSecrets: boolean) => void;
}

export function Onboarding({
  show,
  settings,
  autoStartup,
  onCopyDemo,
  onFinish,
}: OnboardingProps) {
  const [step, setStep] = useState(0);
  const [startup, setStartup] = useState(autoStartup);
  const [privacy, setPrivacy] = useState(settings.skipSecrets);
  const [copied, setCopied] = useState(false);
  const [reveal, setReveal] = useState(false);
  const [copyLabel, setCopyLabel] = useState("Copy this clip");

  useEffect(() => {
    setStartup(autoStartup);
  }, [autoStartup]);

  useEffect(() => {
    setPrivacy(settings.skipSecrets);
  }, [settings.skipSecrets]);

  async function copyDemo() {
    try {
      const inHistory = await onCopyDemo();
      setCopied(true);
      setReveal(true);
      setCopyLabel(inHistory ? "Copied — it's in your history" : "Copied to clipboard");
    } catch {
      setCopyLabel("Copy failed");
    }
  }

  function next() {
    if (step === OB_STEPS - 1) {
      onFinish(startup, privacy);
    } else {
      setStep((value) => Math.min(OB_STEPS - 1, value + 1));
    }
  }

  return (
    <div className={`onboarding${show ? " show" : ""}`} id="onboarding">
      <div className="ob-rail" id="obRail">
        {Array.from({ length: OB_STEPS }).map((_, index) => (
          <span
            key={index}
            className={index === step ? "active" : index < step ? "done" : ""}
          />
        ))}
      </div>

      <div className="ob-body">
        <section className={`ob-step${step === 0 ? " active" : ""}`} data-ob-step={0}>
          <div className="ob-mark">
            <img id="obLogo" src="/logo.png" alt="RYZ ClipSync" />
          </div>
          <div className="ob-eyebrow">Welcome</div>
          <h2 className="ob-title">Your clipboard, remembered.</h2>
          <p className="ob-copy">
            ClipSync quietly keeps everything you copy, so you never lose a link, snippet or
            screenshot again. Nothing leaves your machine.
          </p>
        </section>

        <section className={`ob-step${step === 1 ? " active" : ""}`} data-ob-step={1}>
          <div className="ob-eyebrow">Try it now</div>
          <h2 className="ob-title">Copy something real.</h2>
          <p className="ob-copy">
            This is a genuine clip. Hit copy and watch it land in your history below — the same
            thing happens to anything you copy.
          </p>

          <div className="ob-demo" id="obDemo">
            <div className="ob-demo-head">
              <span className="ob-tag ob-tag-text">TEXT</span>
              <span className="ob-demo-meta" id="obDemoMeta">
                sample clip
              </span>
            </div>
            <div className="ob-demo-body" id="obDemoText">
              RYZ ClipSync — this snippet is now in your history.
            </div>
            <button className={`ob-copy-btn${copied ? " copied" : ""}`} id="obCopyBtn" onClick={copyDemo}>
              <CopyIcon />
              <span id="obCopyLabel">{copyLabel}</span>
            </button>
          </div>

          <div className={`ob-reveal${reveal ? " show" : ""}`} id="obReveal">
            <div className="ob-reveal-head">
              <span className="ob-eyebrow">Captured</span>
              <span className="ob-reveal-tag">Your history</span>
            </div>
            <div className="ob-clip" id="obClip">
              <span className="ob-tag ob-tag-text">TEXT</span>
              <span className="ob-clip-text" id="obClipText">
                {reveal ? OB_DEMO_TEXT : ""}
              </span>
            </div>
          </div>
        </section>

        <section className={`ob-step${step === 2 ? " active" : ""}`} data-ob-step={2}>
          <div className="ob-eyebrow">Images too</div>
          <h2 className="ob-title">Screenshots, captured.</h2>
          <p className="ob-copy">
            Copy an image anywhere and it shows up here instantly — with its dimensions, ready to
            paste back.
          </p>

          <div className="ob-demo">
            <div className="ob-demo-head">
              <span className="ob-tag ob-tag-img">IMAGE</span>
              <span className="ob-demo-meta">gradient swatch</span>
            </div>
            <div className="ob-swatch" id="obSwatch" />
            <div className="ob-dims" id="obDims">
              240 × 120
            </div>
          </div>
        </section>

        <section className={`ob-step${step === 3 ? " active" : ""}`} data-ob-step={3}>
          <div className="ob-mark">
            <SunIcon />
          </div>
          <div className="ob-eyebrow">Stay ready</div>
          <h2 className="ob-title">Two keys. Secrets skipped.</h2>
          <div className="ob-keys">
            <div className="ob-key-row">
              <ZapIcon />
              <span>Open ClipSync anywhere</span>
              <kbd>Ctrl</kbd>
              <kbd>Shift</kbd>
              <kbd>V</kbd>
            </div>
            <div className="ob-key-row">
              <ShieldIcon />
              <span>Passwords &amp; keys auto-skipped</span>
            </div>
          </div>
          <div className="ob-setting">
            <div className="ob-setting-head">
              <span>Start on login</span>
              <label className="toggle-container">
                <span className="toggle-switch">
                  <input
                    type="checkbox"
                    id="obStartupToggle"
                    checked={startup}
                    onChange={(event) => setStartup(event.target.checked)}
                  />
                  <span className="toggle-slider" />
                </span>
              </label>
            </div>
            <p>Runs quietly in the tray. Opens hidden.</p>
          </div>
        </section>

        <section className={`ob-step${step === 4 ? " active" : ""}`} data-ob-step={4}>
          <div className="ob-eyebrow">Yours to tune</div>
          <h2 className="ob-title">Settings, not surprises.</h2>
          <p className="ob-copy">
            Everything above is a switch. Turn secret filtering on or off, choose when old clips
            expire, keep images or drop them.
          </p>

          <div className="ob-keys">
            <div className="ob-key-row">
              <ShieldIcon />
              <span>Secret filtering</span>
              <span className="ob-pill">On / Off</span>
            </div>
            <div className="ob-key-row">
              <ClockIcon />
              <span>Auto-expire history</span>
              <span className="ob-pill">1 / 7 / 30d</span>
            </div>
          </div>
          <div className="ob-setting">
            <div className="ob-setting-head">
              <span>Skip passwords &amp; keys</span>
              <label className="toggle-container">
                <span className="toggle-switch">
                  <input
                    type="checkbox"
                    id="obPrivacyToggle"
                    checked={privacy}
                    onChange={(event) => setPrivacy(event.target.checked)}
                  />
                  <span className="toggle-slider" />
                </span>
              </label>
            </div>
            <p>Leave this on unless you specifically want raw secrets stored.</p>
          </div>
          <p className="ob-hint">
            Everything else lives behind the gear icon, and <kbd>Ctrl</kbd>
            <kbd>,</kbd> opens it from anywhere.
          </p>
        </section>
      </div>

      <div className="ob-foot">
        <button
          className="ob-skip"
          id="obSkip"
          style={{ display: step === OB_STEPS - 1 ? "none" : "block" }}
          onClick={() => onFinish(startup, privacy)}
        >
          Skip
        </button>
        <div className="ob-actions">
          <button
            className="ob-btn ob-btn-ghost"
            id="obBack"
            style={{ display: step === 0 ? "none" : "block" }}
            onClick={() => setStep((value) => Math.max(0, value - 1))}
          >
            Back
          </button>
          <button className="ob-btn ob-btn-primary" id="obNext" onClick={next}>
            {step === OB_STEPS - 1 ? "Start copying" : "Next"}
          </button>
        </div>
      </div>
    </div>
  );
}
