/**
 * 청주대 예비사회적기업 지정·경비 검증 실무 허브 <-> Google 스프레드시트 연동 스크립트
 * 대상 스프레드시트 ID는 Apps Script 프로젝트 속성(SPREADSHEET_ID) 또는 아래 플레이스홀더에 설정하세요.
 */
const SPREADSHEET_ID = PropertiesService.getScriptProperties().getProperty('SPREADSHEET_ID') || 'YOUR_SPREADSHEET_ID_HERE';

function getDbSpreadsheet_() {
  try {
    return SpreadsheetApp.getActiveSpreadsheet() || SpreadsheetApp.openById(SPREADSHEET_ID);
  } catch (e) {
    return SpreadsheetApp.openById(SPREADSHEET_ID);
  }
}

function nowKstString_() {
  return Utilities.formatDate(new Date(), 'Asia/Seoul', 'yyyy-MM-dd HH:mm:ss');
}

function updateDashboardTimestamp_(ss, sheetName, ts) {
  var rowMap = {
    'SVI진단기록': 14,
    '영수증경비검증': 15,
    '2026지침점검': 16,
    '지원금시뮬레이션': 17
  };
  var r = rowMap[sheetName];
  if (!r) return;
  var dash = ss.getSheetByName('요약대시보드');
  if (dash) {
    dash.getRange('F' + r).setValue(ts);
  }
}

function jsonOut_(obj) {
  return ContentService
    .createTextOutput(JSON.stringify(obj))
    .setMimeType(ContentService.MimeType.JSON);
}

function doGet(e) {
  const ss = getDbSpreadsheet_();
  const sheets = ['SVI진단기록', '영수증경비검증', '2026지침점검', '지원금시뮬레이션'];
  const counts = {};
  sheets.forEach(function (name) {
    const sh = ss.getSheetByName(name);
    counts[name] = sh ? Math.max(0, sh.getLastRow() - 1) : 0;
  });
  return jsonOut_({
    ok: true,
    spreadsheetTitle: ss.getName(),
    spreadsheetUrl: ss.getUrl(),
    counts: counts,
    checkedAt: nowKstString_()
  });
}

function doPost(e) {
  try {
    const raw = (e && e.postData && e.postData.contents) ? e.postData.contents : '{}';
    const body = JSON.parse(raw);
    const type = String(body.type || '').trim();
    const p = body.payload || {};
    const ts = nowKstString_();

    if (type === 'ping') {
      return jsonOut_({ ok: true, message: 'Apps Script 연결 정상', timestamp: ts });
    }

    const ss = getDbSpreadsheet_();

    if (type === 'svi') {
      const sh = ss.getSheetByName('SVI진단기록');
      sh.appendRow([
        ts,
        String(p.orgName || ''),
        String(p.targetGroup || ''),
        String(p.missionArea || ''),
        String(p.recommendedType || ''),
        Number(p.score || 0),
        String(p.grade || ''),
        Number(p.reinvestRatio || 0) / 100
      ]);
      updateDashboardTimestamp_(ss, 'SVI진단기록', ts);
      return jsonOut_({ ok: true, sheet: 'SVI진단기록', timestamp: ts });
    }

    if (type === 'receipt') {
      const sh = ss.getSheetByName('영수증경비검증');
      sh.appendRow([
        ts,
        String(p.project || ''),
        String(p.merchant || ''),
        String(p.items || ''),
        Number(p.amount || 0),
        Number(p.supplyAmount || 0),
        Number(p.vatAmount || 0),
        p.eligible ? '적격' : '불인정',
        String(p.category || ''),
        String(p.reason || '')
      ]);
      updateDashboardTimestamp_(ss, '영수증경비검증', ts);
      return jsonOut_({ ok: true, sheet: '영수증경비검증', timestamp: ts });
    }

    if (type === 'guideline') {
      const sh = ss.getSheetByName('2026지침점검');
      sh.appendRow([
        ts,
        String(p.track || ''),
        String(p.social_type || ''),
        String(p.org_form || ''),
        Number(p.passCount || 0),
        Number(p.totalChecks || 0),
        p.ready ? '충족' : '보완필요',
        Number(p.salesLaborRatio || 0) / 100,
        Number(p.empVulnRatio || 0) / 100,
        Number(p.svcVulnRatio || 0) / 100
      ]);
      updateDashboardTimestamp_(ss, '2026지침점검', ts);
      return jsonOut_({ ok: true, sheet: '2026지침점검', timestamp: ts });
    }

    if (type === 'subsidy') {
      const sh = ss.getSheetByName('지원금시뮬레이션');
      sh.appendRow([
        ts,
        String(p.svi_grade || ''),
        Number(p.weekly_hours || 40),
        Number(p.workers_count || 0),
        Number(p.months || 12),
        Number(p.perWorkerMonthly || 0),
        Number(p.totalJobSubsidy || 0),
        Number(p.social_value_created || 0),
        Number(p.estimatedIncentive || 0)
      ]);
      updateDashboardTimestamp_(ss, '지원금시뮬레이션', ts);
      return jsonOut_({ ok: true, sheet: '지원금시뮬레이션', timestamp: ts });
    }

    return jsonOut_({ ok: false, error: '지원하지 않는 type입니다: ' + type });
  } catch (err) {
    return jsonOut_({ ok: false, error: String(err) });
  }
}
