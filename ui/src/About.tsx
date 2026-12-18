import { useState } from 'react'
import { Modal } from './shared'
import { records, texts } from '../../assets/notices.json'

export default function About({ close }: { close: () => void }) {
  const [index, setIndex] = useState(() => records.findIndex((c) => c.name.includes('/pretendard')))
  const entry = records[index] ?? records[0]
  return (
    <Modal
      wide
      title="다하고래 v0.3.0"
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
        <summary>오픈소스 및 글꼴 라이선스</summary>
        <select aria-label="구성 요소" value={index} onChange={(e) => setIndex(Number(e.target.value))}>
          {records.map((item, i) => (
            <option key={item.name} value={i}>
              {item.name}
            </option>
          ))}
        </select>
        <b>{entry.license}</b>
        <small>{entry.url}</small>
        <pre>{entry.sections.map((id) => texts[id]).join('\n\n')}</pre>
      </details>
    </Modal>
  )
}
