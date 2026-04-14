// in practice 프레임워크 없이 vanilla JS로 충분한 규모임.
// React 붙이면 빌드 파이프라인이 생기고 그러면 "단일 바이너리" 장점이 좀 퇴색됨.

let controls = [];
let results = {};  // { "1.1.1": "compliant" | "non-compliant" | "na" }
let selectedDomains = [];

const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => document.querySelectorAll(sel);

// --- Step 1: Setup ---
$('#startBtn').addEventListener('click', async () => {
  const orgName = $('#orgName').value.trim();
  if (!orgName) { alert('조직명을 입력해주세요.'); return; }

  selectedDomains = [...$$('.domain-select input:checked')].map(el => parseInt(el.value));
  if (selectedDomains.length === 0) { alert('최소 1개 도메인을 선택해주세요.'); return; }

  // 서버에서 통제항목 가져오기
  const res = await fetch('/api/controls');
  const allDomains = await res.json();
  controls = allDomains.filter(d => selectedDomains.includes(d.id));

  results = {};
  renderChecklist();
  showStep('checklist');
});

function showStep(name) {
  $$('.step').forEach(el => el.classList.remove('active'));
  $(`#${name}`).classList.add('active');
  window.scrollTo(0, 0);
}

// --- Step 2: Checklist ---
// what usually happens is 사람들이 위에서부터 쭉 내려가면서 클릭하는데
// 도메인 탭으로 점프할 수 있게 해두면 훨씬 편함.

function renderChecklist() {
  // 도메인 탭
  const tabsEl = $('#domainTabs');
  tabsEl.innerHTML = controls.map((d, i) =>
    `<button class="domain-tab ${i === 0 ? 'active' : ''}" data-idx="${i}">
      ${d.id}. ${d.name_ko}<span class="tab-count">(${countControls(d)})</span>
    </button>`
  ).join('');

  tabsEl.querySelectorAll('.domain-tab').forEach(btn => {
    btn.addEventListener('click', () => {
      $$('.domain-tab').forEach(b => b.classList.remove('active'));
      btn.classList.add('active');
      const target = document.getElementById(`domain-${controls[btn.dataset.idx].id}`);
      if (target) target.scrollIntoView({ behavior: 'smooth', block: 'start' });
    });
  });

  // 통제항목 렌더
  const listEl = $('#controlList');
  listEl.innerHTML = controls.map(domain => `
    <div id="domain-${domain.id}">
      <h2 style="margin:20px 0 8px;font-size:1.1em;">
        ${domain.id}. ${domain.name_ko}
        <span style="font-weight:400;color:#666;font-size:0.85em;">${domain.name_en}</span>
      </h2>
      ${domain.categories.map(cat => `
        <div class="category-block">
          <div class="category-title">[${cat.id}] ${cat.name_ko}</div>
          ${cat.controls.map(ctrl => `
            <div class="control-item" data-id="${ctrl.id}">
              <div class="control-info">
                <span class="control-id">${ctrl.id}</span>
                <span class="control-name">${ctrl.name_ko}</span>
                <div class="control-name-en">${ctrl.name_en}</div>
              </div>
              <div class="status-btns">
                <button class="status-btn" data-val="compliant" onclick="setStatus('${ctrl.id}','compliant',this)">준수</button>
                <button class="status-btn" data-val="non-compliant" onclick="setStatus('${ctrl.id}','non-compliant',this)">비준수</button>
                <button class="status-btn" data-val="na" onclick="setStatus('${ctrl.id}','na',this)">N/A</button>
              </div>
            </div>
          `).join('')}
        </div>
      `).join('')}
    </div>
  `).join('');

  updateProgress();
}

function countControls(domain) {
  return domain.categories.reduce((sum, cat) => sum + cat.controls.length, 0);
}

// this can break if 같은 id를 가진 항목이 있으면 (없겠지만)
// 결과가 덮어씌워짐. ISMS-P 기준에서는 id가 유니크하니까 괜찮음.
window.setStatus = function(id, status, btn) {
  results[id] = status;
  const item = btn.closest('.control-item');
  item.querySelectorAll('.status-btn').forEach(b => {
    b.className = 'status-btn';
  });
  const classMap = { 'compliant': 'selected-y', 'non-compliant': 'selected-n', 'na': 'selected-s' };
  btn.classList.add(classMap[status]);
  updateProgress();
};

function updateProgress() {
  const total = getTotalCount();
  const done = Object.keys(results).length;
  const pass = Object.values(results).filter(v => v === 'compliant').length;
  const fail = Object.values(results).filter(v => v === 'non-compliant').length;

  $('#progressText').textContent = `${done} / ${total}`;
  $('#progressFill').style.width = `${(done / total * 100)}%`;

  const rated = pass + fail;
  $('#complianceRate').textContent = rated > 0
    ? `준수율: ${(pass / rated * 100).toFixed(1)}%`
    : '준수율: -';

  $('#submitBtn').disabled = done < total;
}

function getTotalCount() {
  return controls.reduce((sum, d) => sum + countControls(d), 0);
}

// 남은 항목 일괄 N/A — in practice 도메인 3은 개인정보 안 다루는 조직이면 통째로 N/A 처리하는 경우가 많음
$('#bulkNa').addEventListener('click', () => {
  controls.forEach(d => d.categories.forEach(cat => cat.controls.forEach(ctrl => {
    if (!results[ctrl.id]) {
      results[ctrl.id] = 'na';
      const item = document.querySelector(`.control-item[data-id="${ctrl.id}"]`);
      if (item) {
        item.querySelectorAll('.status-btn').forEach(b => b.className = 'status-btn');
        item.querySelector('[data-val="na"]').classList.add('selected-s');
      }
    }
  })));
  updateProgress();
});

// --- Step 3: Submit & Result ---
let reportBlob = null;

$('#submitBtn').addEventListener('click', async () => {
  const payload = {
    org_name: $('#orgName').value.trim(),
    scope: $('#scope').value.trim() || null,
    results: Object.entries(results).map(([id, status]) => ({ id, status })),
  };

  const res = await fetch('/api/check', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });

  const md = await res.text();
  reportBlob = new Blob([md], { type: 'text/markdown' });

  renderResult();
  showStep('result');
});

function renderResult() {
  const pass = Object.values(results).filter(v => v === 'compliant').length;
  const fail = Object.values(results).filter(v => v === 'non-compliant').length;
  const na = Object.values(results).filter(v => v === 'na').length;
  const rated = pass + fail;
  const rate = rated > 0 ? (pass / rated * 100).toFixed(1) : '0.0';

  let html = `
    <div class="summary-grid">
      <div class="summary-card pass"><div class="num">${pass}</div><div class="label">준수</div></div>
      <div class="summary-card fail"><div class="num">${fail}</div><div class="label">비준수</div></div>
      <div class="summary-card na"><div class="num">${na}</div><div class="label">해당없음</div></div>
    </div>
    <p style="text-align:center;font-size:1.2em;margin-bottom:20px;">
      준수율: <strong>${rate}%</strong>
      ${parseFloat(rate) >= 80 ? ' ✅ 인증 신청 권장 기준 충족' : ' ⚠️ 인증 신청 전 개선 필요'}
    </p>
  `;

  // 비준수 항목 표시
  const failItems = Object.entries(results).filter(([, v]) => v === 'non-compliant');
  if (failItems.length > 0) {
    html += '<div class="gap-section"><h3>비준수 항목 목록</h3>';
    for (const [id] of failItems) {
      const ctrl = findControl(id);
      if (ctrl) {
        html += `<div class="gap-item"><span class="gap-id">${id}</span> ${ctrl.name_ko}</div>`;
      }
    }
    html += '</div>';
  }

  $('#summary').innerHTML = html;
}

function findControl(id) {
  for (const d of controls) {
    for (const cat of d.categories) {
      for (const ctrl of cat.controls) {
        if (ctrl.id === id) return ctrl;
      }
    }
  }
  return null;
}

$('#downloadBtn').addEventListener('click', () => {
  if (!reportBlob) return;
  const a = document.createElement('a');
  a.href = URL.createObjectURL(reportBlob);
  a.download = `isms-p-report-${new Date().toISOString().slice(0,10)}.md`;
  a.click();
});

$('#restartBtn').addEventListener('click', () => {
  results = {};
  showStep('setup');
});
