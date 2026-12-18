export interface FdaGuideModalProps {
  open: boolean;
  onOpenSettings(): void;
  onRelaunch(): void;
  onClose(): void;
}

const APP_NAME = "MacCrumbs";

export function FdaGuideModal({ open, onOpenSettings, onRelaunch, onClose }: FdaGuideModalProps) {
  if (!open) return null;
  return (
    <div className="overlay" onClick={onClose}>
      <div className="modal fda-guide" role="dialog" aria-modal="true" aria-labelledby="fda-title" onClick={(e) => e.stopPropagation()}>
        <h2 id="fda-title">전체 디스크 접근 권한 켜기</h2>
        <p className="fda-lead">macOS가 메일·사파리 등 일부 폴더를 막고 있음. 아래 순서대로 한 번만 켜면 됨</p>
        <ol className="fda-steps">
          <li>
            <button className="link" onClick={onOpenSettings}>시스템 설정 열기</button> → <b>개인정보 보호 및 보안</b>
          </li>
          <li>
            목록을 내려서 <b>전체 디스크 접근 권한</b> 클릭
          </li>
          <li>
            <b>{APP_NAME}</b> 스위치 켜기. 목록에 없으면 아래 <b>+</b> 눌러 응용 프로그램 폴더에서 {APP_NAME} 추가
          </li>
          <li>
            폴더 선택 창이 뜨면 왼쪽 아래 <b>시스템 보호 기능 우회</b> 클릭
          </li>
          <li>
            경고 창의 빨간 <b>확인</b> 3개를 모두 누른 뒤 <b>전체 디스크 접근 켜기</b> 클릭
          </li>
          <li>
            "종료 후 다시 열기" 창이 뜨면 <b>나중에</b> 선택 → 아래 <b>다시 시작</b> 클릭
          </li>
        </ol>
        <p className="fda-note">권한은 앱을 다시 시작해야 적용됨. 다시 시작 후 스캔하면 막혔던 폴더도 포함됨</p>
        <div className="buttons">
          <button onClick={onClose}>닫기</button>
          <button className="primary" onClick={onRelaunch}>{APP_NAME} 다시 시작</button>
        </div>
      </div>
    </div>
  );
}
