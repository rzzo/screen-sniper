export type CaptureMode = 'area' | 'window' | 'fullscreen';
export type ExportTarget = 'clipboard' | 'file' | 'share';
export type AIOptimizeMode = 'prompt_optimize' | 'image_to_text';
export type CapturePermissionState = 'granted' | 'denied' | 'not_determined';

export type AnnotationTextItem = {
  id: string;
  kind: 'text';
  x: number;
  y: number;
  text: string;
  color: string;
  fontSize: number;
};

export type AnnotationArrowItem = {
  id: string;
  kind: 'arrow';
  x: number;
  y: number;
  x2: number;
  y2: number;
  color: string;
  strokeWidth: number;
};

export type AnnotationRectItem = {
  id: string;
  kind: 'rect';
  x: number;
  y: number;
  width: number;
  height: number;
  color: string;
  strokeWidth: number;
};

export type AnnotationBlurItem = {
  id: string;
  kind: 'blur';
  x: number;
  y: number;
  width: number;
  height: number;
  strength: number;
};

export type AnnotationItem =
  | AnnotationTextItem
  | AnnotationArrowItem
  | AnnotationRectItem
  | AnnotationBlurItem;

export type AnnotationDoc = {
  version: 1;
  canvas: {
    width: number;
    height: number;
  };
  items: AnnotationItem[];
};

export type CaptureResult = {
  id: string;
  filePath: string;
  width: number;
  height: number;
  createdAt: string;
};

export type CaptureRecord = CaptureResult & {
  thumbPath: string | null;
  annotation: AnnotationDoc | null;
};

export type CapturePage = {
  items: CaptureRecord[];
  nextCursor: string | null;
};

export type CapturePermissionStatus = {
  screenRecording: CapturePermissionState;
};

export type CapturePermissionRequestResult = {
  granted: boolean;
};

export type DisplayInfo = {
  id: number;
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
};

export type CaptureRect = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type WindowCandidate = {
  id: number;
  title: string;
  ownerName: string;
  layer: number;
  x: number;
  y: number;
  width: number;
  height: number;
  displayId: number | null;
};

export type CaptureSessionStartResult = {
  sessionId: string;
};

export type ExportOptions = {
  destination?: string;
  revealInFinder?: boolean;
};

export type ExportResult = {
  target: ExportTarget;
  path: string;
};

export type Action = {
  id: string;
  name: string;
  template: string;
  enabled: boolean;
  createdAt: string;
};

export type ActionRunResult = {
  actionId: string;
  output: string;
};

export type AIOptimizeInput = {
  mode: AIOptimizeMode;
  prompt?: string;
  captureId?: string;
  model?: string;
};

export type AIOptimizeOutput = {
  mode: AIOptimizeMode;
  content: string;
};

export type Hotkeys = {
  openToolbar: string;
  areaCapture: string;
  fullCapture: string;
};

export type AppSettings = {
  hotkeys: Hotkeys;
  saveDir: string;
  fileFormat: 'png' | 'jpg';
  launchAtLogin: boolean;
  aiEnabled: boolean;
  onboardingCompleted: boolean;
  toolbarPosition?: {
    x: number;
    y: number;
  };
  lastMonitorId?: number;
};
