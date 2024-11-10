<script lang="ts">
    import type { CardData } from "$lib/cards";
    import { cardStates, io } from "$lib/socket";

    const { id, name, free = false, disabled = false }: CardData & { disabled?: boolean } = $props();

    const handleClick = () => {
        if (disabled) return;

        $io.emit("toggle", id);
    };
</script>

<button
    class="card-base"
    class:card-active={$cardStates[id] && !free}
    class:card-free={free}
    disabled={disabled}
    onclick={handleClick}
>
    {name}
</button>
