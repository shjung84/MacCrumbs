import type { IconName } from "../components/icons";

export interface CategoryMeta {
  icon: IconName;
  description: string;
}

export const CATEGORY_META: Record<string, CategoryMeta> = {
  user_cache: { icon: "trash", description: "앱이 임시로 저장한 캐시. 지워도 다음 실행 때 다시 만들어짐" },
  logs: { icon: "file", description: "앱과 시스템이 생성한 로그 파일로, 삭제해도 안전함" },
  dev_cache: { icon: "code", description: "npm·pip·Gradle·Xcode 등 개발 도구 캐시. 다음 빌드나 설치가 잠시 느려질 뿐임" },
  xcode_archives: { icon: "archive", description: "배포 빌드 아카이브. dSYM 이 들어 있어 복구가 어려우므로 휴지통으로 이동" },
  media_cache: { icon: "film", description: "CapCut 이 내 영상으로 만든 리프레임·프록시·썸네일·파형 찌꺼기. 효과·음악·폰트 같은 리소스는 다시 받아야 해서 일괄 선택에서 빠짐. 휴지통으로 이동" },
  trash: { icon: "trash", description: "휴지통에 들어 있는 파일. 비우면 바로 공간이 확보됨" },
  browser_cache: { icon: "globe", description: "브라우저 페이지 캐시. 쿠키·로그인·북마크는 건드리지 않음" },
  mail_attachments: { icon: "mail", description: "Mail 앱이 내려받은 첨부 사본. 원본은 메일함에 남아 있음" },
  ios_backups: { icon: "phone", description: "iPhone·iPad 로컬 백업. 필요 없는 기기의 백업만 골라서 휴지통으로" },
  old_downloads: { icon: "download", description: "다운로드 폴더에서 90일 넘게 손대지 않은 항목" },
  app_leftovers: { icon: "box", description: "삭제된 앱이 남긴 설정·컨테이너. 같은 회사 앱이 남아 있으면 잡지 않음" },
  launch_agents: { icon: "sparkles", description: "실행 파일이 사라져 동작하지 않는 로그인 시작 항목" },
  large_files: { icon: "layers", description: "1 GB 이상 파일. 골라서 휴지통으로 이동. 전체 선택엔 포함 안 됨" },
};

export const metaOf = (id: string): CategoryMeta => CATEGORY_META[id] ?? { icon: "file", description: "" };
