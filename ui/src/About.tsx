import { useState } from 'react'
import { Modal } from './shared'
import { displayVersion } from './model'
import projectLicense from '../../LICENSE?raw'
import appNotices from '../../assets/notices.json'
import type { Desktop } from './controller'
import { UtilityTerms } from './UtilityTerms'

function LicenseList({
  data,
  label,
  initial,
}: {
  data: typeof appNotices
  label: string
  initial: string
}) {
  const [index, setIndex] = useState(() =>
    Math.max(
      0,
      data.records.findIndex((c) => c.name.includes(initial)),
    ),
  )
  const entry = data.records[index]
  return (
    <>
      <select aria-label={label} value={index} onChange={(e) => setIndex(Number(e.target.value))}>
        {data.records.map((item, i) => (
          <option key={item.name} value={i}>
            {item.name}
          </option>
        ))}
      </select>
      <b>{entry.license}</b>
      <small>{entry.url}</small>
      <pre>{entry.sections.map((id) => data.texts[id]).join('\n\n')}</pre>
    </>
  )
}

export default function About({ d, close }: { d: Desktop; close: () => void }) {
  const [tools, setTools] = useState<typeof appNotices>()
  const [error, setError] = useState(false)
  return (
    <Modal
      wide
      title={`다하고래 v${displayVersion}`}
      close={close}
      actions={
        <button className="btn primary" onClick={close}>
          확인
        </button>
      }
    >
      <p className="about-note">
        <b>유틸리티 센터</b>전체 버전 확인은 WinGet 원본을 갱신하고 Microsoft 포터블 도구 2종을 임시로
        받아 서명을 확인합니다. 이음오피스는 설치 여부를 먼저 확인하고, 개별 선택과 동의를 거쳐 지정한
        버전의 설치 파일을 받습니다. 외부 목록은 실행 파일 옆의 catalog.custom.json에서 읽습니다.
      </p>
      <p className="about-note">
        <b>GPU 드라이버</b>GeForce GTX 10·16 / RTX 20·30·40·50을 지원합니다. NVIDIA에서 GTX 10은 보안
        업데이트를, 나머지는 Game Ready와 Studio 버전을 조회합니다. 조회에 실패하면 공식 수동 검색으로
        안내합니다. Radeon은 AMD 공식 모델·시리즈 페이지와 자동 감지·통합 페이지로 연결합니다. 드라이버는
        제조사 사이트에서 직접 다운로드하고 설치합니다.
      </p>
      <p className="about-note">
        <b>포맷 후 출고 준비</b>사양 감지와 검수는 읽기 전용입니다. 안전 마무리는 확인한 설정만
        변경합니다. 설정 백업에는 설치한 앱이나 개인 파일이 들어가지 않습니다. 출고 카드는 복사할 때까지
        앱 안에서만 만듭니다.
      </p>
      <details className="notices">
        <summary>외부 프로그램 이용 조건</summary>
        <p className="fine">
          다하고래는 무료로 공개하는 Windows 유틸리티입니다. 외부 앱은 각 제작자의 약관을 따릅니다.
          업무에 쓰거나 고객 PC에 설치해 전달할 때는 사용권과 배포 조건을 따로 확인하세요.
        </p>
        <ul className="terms-directory">
          {d.startup?.catalog
            .filter((app) => app.section !== 'custom')
            .map((app) => (
              <li key={app.id}>
                <b>{app.name}</b>
                <UtilityTerms app={app} openTool={d.openTool} />
              </li>
            ))}
        </ul>
      </details>
      <details className="notices">
        <summary>다하고래 소스 라이선스 · MIT</summary>
        <pre>{projectLicense}</pre>
      </details>
      <details className="notices">
        <summary>오픈소스 및 글꼴 라이선스</summary>
        <LicenseList data={appNotices} label="구성 요소" initial="/pretendard" />
      </details>
      <details
        className="notices"
        onToggle={(e) => {
          if (!e.currentTarget.open || tools) return
          setError(false)
          import('../../assets/toolchain-notices.json')
            .then(({ default: data }) => setTools(data))
            .catch(() => setError(true))
        }}
      >
        <summary>Rust 표준 라이브러리 및 빌드 도구 고지</summary>
        {tools ? (
          <LicenseList
            data={tools}
            label="표준 라이브러리 및 빌드 도구"
            initial="Rust Standard Library"
          />
        ) : (
          <p className="fine" role="status">
            {error
              ? '고지를 열지 못했습니다. 접었다가 다시 펼쳐 주세요.'
              : '내장 고지를 불러오는 중입니다.'}
          </p>
        )}
      </details>
    </Modal>
  )
}
