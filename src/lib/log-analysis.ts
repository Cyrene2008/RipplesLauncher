export type LogSeverity = 'info' | 'warning' | 'error'

export interface LogFinding {
  id: string
  severity: LogSeverity
  title: string
  detail: string
  suggestion: string
}

interface LogRule {
  id: string
  pattern: RegExp
  severity: LogSeverity
  title: string
  detail: string
  suggestion: string
}

const rules: LogRule[] = [
  {
    id: 'out-of-memory',
    pattern: /OutOfMemoryError|Java heap space/i,
    severity: 'error',
    title: '世界的内存不够用了……',
    detail: '它想记住的东西太多，装不下了。',
    suggestion: '去「习惯」里把留给世界的内存调大一点，再轻轻推一次门，好吗？',
  },
  {
    id: 'class-version',
    pattern: /Unsupported class file major version|class file version/i,
    severity: 'error',
    title: 'Java 和这个世界对不上……',
    detail: '这扇门需要另一把钥匙，当前 Java 的版本不合适。',
    suggestion: '换一个更合适的 Java 版本；较新的世界通常需要 Java 21 或更高。',
  },
  {
    id: 'missing-dependency',
    pattern:
      /Missing or unsupported mandatory dependencies|Missing dependency|requires .* which is missing|mod resolution failed/i,
    severity: 'error',
    title: '有一件必需的行李没有带上……',
    detail: '某个模组在找它的前置，可是 mods 里没有找到。',
    suggestion: '去模组的说明页看看它需要什么前置，再把前置放进同一个 mods 文件夹。',
  },
  {
    id: 'duplicate-mods',
    pattern: /DuplicateModsFoundException|Found duplicate mods|duplicate mod/i,
    severity: 'error',
    title: '有两件一模一样的行李……',
    detail: '同一个模组出现了不止一次，它们会互相打架。',
    suggestion: '在 mods 里只留下一个版本，重复的先收起来，再试一次。',
  },
  {
    id: 'mixin',
    pattern: /Mixin apply failed|MixinBootstrap|mixin.*failed|MixinTransformerError/i,
    severity: 'error',
    title: '有一段旋律接不上……',
    detail: '某个模组想在游戏里改一小段旋律，但版本没有对上。',
    suggestion: '先停用最近加入或更新的模组，看看是哪一件在捣乱。',
  },
  {
    id: 'graphics',
    pattern:
      /Couldn't set pixel format|GLFW error|The driver does not appear to support OpenGL|OpenGL.*(error|failed)|EXCEPTION_ACCESS_VIOLATION.*(nvoglv|atio|ig)/i,
    severity: 'warning',
    title: '显卡没有接住这束光……',
    detail: '世界在打开画面时遇到了驱动或 OpenGL 的问题。',
    suggestion: '更新显卡驱动；如果开了光影，先关掉光影再试一次。',
  },
  {
    id: 'main-class',
    pattern: /Could not find or load main class|ClassNotFoundException|NoClassDefFoundError/i,
    severity: 'error',
    title: '世界找不到入口……',
    detail: '启动参数指向的主类或某个库没有出现在 classpath 里。',
    suggestion: '检查 versions 与 libraries 是否完整；缺文件的路径通常会写在日志的上一行。',
  },
  {
    id: 'java-option',
    pattern: /Unrecognized option|Unrecognized VM option|Invalid maximum heap size|Improperly specified VM option/i,
    severity: 'error',
    title: 'Java 不认识这句咒语……',
    detail: '自定义 JVM 参数和当前 Java 版本不匹配。',
    suggestion: '先清空自定义 JVM 参数，或用更保守的参数再试一次。',
  },
  {
    id: 'crash-report',
    pattern: /The game crashed whilst|Crash report saved to|This crash report has been saved/i,
    severity: 'error',
    title: '世界跌倒了……',
    detail: '游戏生成了崩溃报告，里面会留下它跌倒前看到的最后几页。',
    suggestion: '去 crash-reports 里找最新的报告；人家也会在「心跳」里陪你一起找线索。',
  },
  {
    id: 'mod-conflict',
    pattern: /Incompatible mods found|incompatible mod|mod .* is incompatible/i,
    severity: 'error',
    title: '这些小家伙合不来……',
    detail: '有两个模组对同一段世界提出了不同的要求。',
    suggestion: '查看崩溃报告里的不兼容列表，先停用其中一件，再慢慢把它们排好。',
  },
]

export function analyzeLog(lines: string[]): LogFinding[] {
  const text = lines.join('\n')
  const findings: LogFinding[] = []
  for (const rule of rules) {
    if (rule.pattern.test(text)) {
      findings.push({
        id: rule.id,
        severity: rule.severity,
        title: rule.title,
        detail: rule.detail,
        suggestion: rule.suggestion,
      })
    }
  }
  return findings.slice(0, 6)
}
