import init, {
  add_claim_json,
  get_claim_json,
  inspect_ledger_json,
  query_due_json,
  query_subject_json,
} from "./pkg/onrecord_playground.js";

const DEMO_CONFLICT = [
  '{"id":"claim-32f4daa576031420","text":"Staging deploy v2.4.0 failed health check on us-east-1","asserter":"agent-ops","asserted_at":"2026-01-10T09:00:00Z","evidence":[{"source":"trace","reference":"run-101"}],"supersedes":null,"subject":"deploy","due":"2026-01-15"}',
  '{"id":"claim-f649cbd377931778","text":"Staging deploy v2.4.1 passed health check after config rollback","asserter":"agent-ops","asserted_at":"2026-01-11T14:30:00Z","evidence":[{"source":"trace","reference":"run-108"},{"source":"log","reference":"deploy-20260111"}],"supersedes":"claim-32f4daa576031420","subject":"deploy","due":"2026-01-25"}',
  '{"id":"claim-6d14311a110300c3","text":"Canary synthetic probe still reports elevated 502 rate on staging","asserter":"agent-canary","asserted_at":"2026-01-11T15:00:00Z","evidence":[{"source":"metric","reference":"probe-884"}],"supersedes":null,"subject":"deploy","due":"2026-01-20"}',
].join("\n") + "\n";

function buildPresets() {
  const linear = (() => {
    const r1 = JSON.parse(add_claim_json("", "Latency p99 jumped to 940ms on api-west", "agent-a", "2026-02-01T10:00:00Z", "metric:prom-91", "", "api-latency", "2026-02-10"));
    const r2 = JSON.parse(add_claim_json(r1.jsonl, "Root cause isolated to stale connection pool", "agent-a", "2026-02-01T10:20:00Z", "trace:span-812", r1.id, "api-latency", "2026-02-10"));
    const r3 = JSON.parse(add_claim_json(r2.jsonl, "Pool resized and p99 stabilized at 112ms", "agent-a", "2026-02-01T11:05:00Z", "trace:span-845, metric:prom-94", r2.id, "api-latency", ""));
    return { jsonl: r3.jsonl, subject: "api-latency", id: r3.id, due: "2026-02-15" };
  })();

  const inherit = (() => {
    const r1 = JSON.parse(add_claim_json("", "Primary TLS cert expires in 14 days", "agent-sec", "2026-03-01T08:00:00Z", "scan:cert-19", "", "tls-cert", "2026-03-10"));
    const r2 = JSON.parse(add_claim_json(r1.jsonl, "Renewal queued in cert-manager without subject override", "agent-ops", "2026-03-02T09:00:00Z", "job:cm-402", r1.id, "", "2026-03-08"));
    return { jsonl: r2.jsonl, subject: "tls-cert", id: r2.id, due: "2026-03-15" };
  })();

  const dueWithdraw = (() => {
    const r1 = JSON.parse(add_claim_json("", "Rotate staging webhook secret", "agent-sec", "2026-04-01T12:00:00Z", "audit:sec-7", "", "webhook-secret", "2026-04-10"));
    const r2 = JSON.parse(add_claim_json(r1.jsonl, "Verify backup restore drill", "agent-ops", "2026-04-01T13:00:00Z", "runbook:bk-2", "", "backup-drill", "2026-04-20"));
    const r3 = JSON.parse(add_claim_json(r2.jsonl, "Webhook secret rotated and verified (due cleared)", "agent-sec", "2026-04-05T15:00:00Z", "log:rot-88", r1.id, "webhook-secret", ""));
    return { jsonl: r3.jsonl, subject: "webhook-secret", id: r3.id, due: "2026-04-15" };
  })();

  const tampered = DEMO_CONFLICT.replace(
    "failed health check",
    "PASSED health check"
  );

  return [
    {
      id: "conflict",
      label: "Deploy Conflict (2 Live Heads)",
      jsonl: DEMO_CONFLICT,
      subject: "deploy",
      due: "2026-02-01",
      claimId: "claim-f649cbd377931778",
    },
    {
      id: "linear",
      label: "Linear Supersession Chain",
      jsonl: linear.jsonl,
      subject: linear.subject,
      due: linear.due,
      claimId: linear.id,
    },
    {
      id: "inherit",
      label: "Subject Inheritance (OR-8b)",
      jsonl: inherit.jsonl,
      subject: inherit.subject,
      due: inherit.due,
      claimId: inherit.id,
    },
    {
      id: "due",
      label: "Due Withdrawal & Schedule",
      jsonl: dueWithdraw.jsonl,
      subject: dueWithdraw.subject,
      due: dueWithdraw.due,
      claimId: dueWithdraw.id,
    },
    {
      id: "tamper",
      label: "Tampered Line-1 Attack",
      jsonl: tampered,
      subject: "deploy",
      due: "2026-02-01",
      claimId: "claim-32f4daa576031420",
    },
  ];
}

let presets = [];
let activePresetId = "conflict";
let activeTab = "subject";

const editor = document.getElementById("jsonl-editor");
const statusBanner = document.getElementById("status-banner");
const defectsBox = document.getElementById("defects-box");
const claimCards = document.getElementById("claim-cards");
const graphSummary = document.getElementById("graph-summary");
const queryOutput = document.getElementById("query-output");
const qSubject = document.getElementById("q-subject");
const qDue = document.getElementById("q-due");
const qId = document.getElementById("q-id");
const addFeedback = document.getElementById("add-feedback");

function esc(s) {
  return String(s)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

function render() {
  const jsonl = editor.value;
  const info = JSON.parse(inspect_ledger_json(jsonl));
  const conflicts = info.conflicts || [];
  const defects = info.defects || [];
  const claims = info.claims || [];

  if (!info.sound) {
    statusBanner.className = "status-banner status-defect";
    statusBanner.innerHTML = `<span>EXIT 1: ${defects.length} audit defect(s) detected</span><span class="badge badge-defect">TAMPER / INVALID</span>`;
    defectsBox.hidden = false;
    defectsBox.innerHTML = defects.map((d) => `<div>${esc(d)}</div>`).join("");
  } else if (conflicts.length > 0) {
    statusBanner.className = "status-banner status-conflict";
    statusBanner.innerHTML = `<span>the record is sound (${info.claim_count} claims) | ${conflicts.length} active subject conflict(s): ${esc(conflicts.join(", "))}</span><span class="badge badge-conflict">CONFLICT</span>`;
    defectsBox.hidden = true;
  } else {
    statusBanner.className = "status-banner status-sound";
    statusBanner.innerHTML = `<span>the record is sound (${info.claim_count} claims, 0 conflicts)</span><span class="badge badge-sound">SOUND</span>`;
    defectsBox.hidden = true;
  }

  const liveCount = claims.filter((c) => c.live).length;
  graphSummary.textContent = `${claims.length} claims | ${liveCount} live heads | ${(info.subjects || []).length} subjects`;

  claimCards.innerHTML = claims
    .map((entry) => {
      const c = entry.claim || {};
      const answers = entry.answers || [];
      const inConflict = entry.live && answers.some((s) => conflicts.includes(s));
      const cardClass = [
        "claim-card",
        inConflict ? "is-conflict" : "",
        entry.live ? "" : "is-superseded",
      ]
        .filter(Boolean)
        .join(" ");
      const badge = !entry.live
        ? '<span class="badge badge-superseded">SUPERSEDED</span>'
        : inConflict
          ? '<span class="badge badge-conflict">LIVE CONFLICT</span>'
          : '<span class="badge badge-live">LIVE HEAD</span>';
      const ev = Array.isArray(c.evidence)
        ? c.evidence
            .map((e) => `<span class="chip">${esc(e.source)}:${esc(e.reference)}</span>`)
            .join("")
        : "";
      const sup = c.supersedes
        ? `<span class="chip">supersedes: ${esc(c.supersedes)}</span>`
        : "";
      const due = c.due ? `<span class="chip">due: ${esc(c.due)}</span>` : "";
      const subj = answers.length
        ? `<span class="chip">answers: ${esc(answers.join(", "))}</span>`
        : "";
      return `
        <div class="${cardClass}">
          <div class="claim-top">
            <span class="claim-id">[${entry.position}] ${esc(c.id || "(missing id)")}</span>
            ${badge}
          </div>
          <div class="claim-text">${esc(c.text || "")}</div>
          <div class="claim-meta">${esc(c.asserter || "")} @ ${esc(c.asserted_at || "")}</div>
          <div class="chips">${subj}${sup}${due}${ev}</div>
        </div>
      `;
    })
    .join("");

  renderQuery();
}

function renderQuery() {
  const jsonl = editor.value;
  if (activeTab === "check") {
    queryOutput.textContent = inspect_ledger_json(jsonl);
    return;
  }
  let resStr = "{}";
  if (activeTab === "subject") {
    resStr = query_subject_json(jsonl, qSubject.value);
  } else if (activeTab === "due") {
    resStr = query_due_json(jsonl, qDue.value);
  } else if (activeTab === "get") {
    resStr = get_claim_json(jsonl, qId.value);
  }
  const parsed = JSON.parse(resStr);
  queryOutput.textContent = parsed.ok
    ? JSON.stringify(parsed.document, null, 2)
    : `error, ${parsed.error}`;
}

function loadPreset(presetId) {
  activePresetId = presetId;
  const preset = presets.find((p) => p.id === presetId) || presets[0];
  editor.value = preset.jsonl;
  qSubject.value = preset.subject;
  qDue.value = preset.due;
  qId.value = preset.claimId;
  addFeedback.textContent = "";
  for (const btn of document.querySelectorAll(".preset-btn")) {
    btn.classList.toggle("active", btn.dataset.id === preset.id);
  }
  render();
}

async function boot() {
  await init();
  presets = buildPresets();

  const presetRow = document.getElementById("presets");
  presetRow.innerHTML = presets
    .map((p) => `<button type="button" class="preset-btn" data-id="${p.id}">${esc(p.label)}</button>`)
    .join("");
  presetRow.addEventListener("click", (ev) => {
    const btn = ev.target.closest(".preset-btn");
    if (btn) loadPreset(btn.dataset.id);
  });

  editor.addEventListener("input", render);
  qSubject.addEventListener("input", renderQuery);
  qDue.addEventListener("input", renderQuery);
  qId.addEventListener("input", renderQuery);

  for (const tabBtn of document.querySelectorAll(".tab-btn")) {
    tabBtn.addEventListener("click", () => {
      activeTab = tabBtn.dataset.tab;
      for (const b of document.querySelectorAll(".tab-btn")) {
        b.classList.toggle("active", b === tabBtn);
      }
      document.getElementById("q-subject-wrap").hidden = activeTab !== "subject";
      document.getElementById("q-due-wrap").hidden = activeTab !== "due";
      document.getElementById("q-id-wrap").hidden = activeTab !== "get";
      renderQuery();
    });
  }

  document.getElementById("tamper-btn").addEventListener("click", () => {
    const lines = editor.value.split("\n");
    if (lines.length > 0 && lines[0].trim().length > 0) {
      lines[0] = lines[0].includes("failed")
        ? lines[0].replace("failed", "PASSED")
        : lines[0].replace('"text":"', '"text":"TAMPERED: ');
      editor.value = lines.join("\n");
      addFeedback.textContent = "Mutated 1 field on line 1 without updating its position-bound ID.";
      render();
    }
  });

  document.getElementById("fork-btn").addEventListener("click", () => {
    const info = JSON.parse(inspect_ledger_json(editor.value));
    const supersededClaim = (info.claims || []).find((c) => !c.live);
    if (!supersededClaim) {
      addFeedback.textContent = "Current ledger has no superseded claim yet; append one with Supersedes first.";
      return;
    }
    const targetId = supersededClaim.claim.id;
    const res = JSON.parse(
      add_claim_json(
        editor.value,
        "Fork attempt against already-superseded claim",
        "rogue-agent",
        "2026-01-12T12:00:00Z",
        "trace:fork-test",
        targetId,
        "deploy",
        ""
      )
    );
    addFeedback.textContent = res.ok
      ? `Appended ${res.id}`
      : `REFUSED (exit 1): ${res.error}`;
  });

  document.getElementById("reset-btn").addEventListener("click", () => loadPreset(activePresetId));

  const themes = ["auto", "dark", "light"];
  let tIdx = 0;
  document.getElementById("theme-btn").addEventListener("click", (ev) => {
    tIdx = (tIdx + 1) % themes.length;
    document.documentElement.dataset.theme = themes[tIdx];
    ev.target.textContent = `Theme: ${themes[tIdx][0].toUpperCase()}${themes[tIdx].slice(1)}`;
  });

  document.getElementById("add-form").addEventListener("submit", (ev) => {
    ev.preventDefault();
    const res = JSON.parse(
      add_claim_json(
        editor.value,
        document.getElementById("add-text").value,
        document.getElementById("add-asserter").value,
        document.getElementById("add-at").value,
        document.getElementById("add-evidence").value,
        document.getElementById("add-supersedes").value,
        document.getElementById("add-subject").value,
        document.getElementById("add-due").value
      )
    );
    if (res.ok) {
      editor.value = res.jsonl;
      qId.value = res.id;
      addFeedback.textContent = `Appended ${res.id}`;
      render();
    } else {
      addFeedback.textContent = `REFUSED: ${res.error}`;
    }
  });

  loadPreset("conflict");
}

boot();
