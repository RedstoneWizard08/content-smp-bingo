<script lang="ts">
    const { name, state, free }: { name: string; state: boolean; free: boolean } = $props();
</script>

<div class="card-view-base" class:card-view-active={state && !free} class:card-view-free={free}>
    {name}
</div>
