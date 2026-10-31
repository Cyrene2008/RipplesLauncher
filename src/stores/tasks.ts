import { defineStore } from 'pinia'
import { computed, ref } from 'vue'

export type TaskStatus = 'running' | 'done' | 'error' | 'canceled'
export type TaskStepStatus = 'pending' | 'running' | 'done' | 'error'

export interface TaskStep {
  label: string
  status: TaskStepStatus
}

export interface TaskItem {
  id: string
  title: string
  detail: string
  status: TaskStatus
  progress: number
  steps: TaskStep[]
  createdAt: number
  error?: string
}

function createId(): string {
  return `task-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`
}

export const useTasksStore = defineStore('tasks', () => {
  const tasks = ref<TaskItem[]>([])

  const activeCount = computed(() => tasks.value.filter((task) => task.status === 'running').length)
  const recent = computed(() => [...tasks.value].sort((a, b) => b.createdAt - a.createdAt))
  const hasFinished = computed(() => tasks.value.some((task) => task.status !== 'running'))

  function find(id: string): TaskItem | undefined {
    return tasks.value.find((task) => task.id === id)
  }

  function create(title: string, detail: string, steps: string[]): TaskItem {
    const task: TaskItem = {
      id: createId(),
      title,
      detail,
      status: 'running',
      progress: 0,
      steps: steps.map((label) => ({ label, status: 'pending' })),
      createdAt: Date.now(),
    }
    tasks.value.unshift(task)
    return task
  }

  function setStep(id: string, index: number, status: TaskStepStatus): void {
    const task = find(id)
    if (!task || !task.steps[index]) return
    task.steps[index].status = status
    const finished = task.steps.filter(
      (step) => step.status === 'done' || step.status === 'error',
    ).length
    task.progress = Math.max(task.progress, Math.round((finished / task.steps.length) * 100))
  }

  function setProgress(id: string, progress: number): void {
    const task = find(id)
    if (task) task.progress = Math.max(0, Math.min(100, Math.round(progress)))
  }

  function complete(id: string): void {
    const task = find(id)
    if (!task) return
    task.status = 'done'
    task.progress = 100
    task.steps.forEach((step) => {
      step.status = 'done'
    })
  }

  function fail(id: string, error: string): void {
    const task = find(id)
    if (!task) return
    task.status = 'error'
    task.error = error
    const running = task.steps.find((step) => step.status === 'running')
    if (running) running.status = 'error'
  }

  function remove(id: string): void {
    tasks.value = tasks.value.filter((task) => task.id !== id)
  }

  function clearFinished(): void {
    tasks.value = tasks.value.filter((task) => task.status === 'running')
  }

  return {
    tasks,
    activeCount,
    recent,
    hasFinished,
    create,
    setStep,
    setProgress,
    complete,
    fail,
    remove,
    clearFinished,
  }
})
