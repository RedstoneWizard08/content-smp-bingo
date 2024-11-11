<script lang="ts">
    import { board, sendSocketData } from "$lib/socket";
    import type { CardData } from "$lib/types";

    const { id, name, index }: CardData & { index: number } = $props();

    const handleClick = () => {
        sendSocketData({ type: "Toggle", data: index });
    };
</script>

<button
    class="card-base"
    class:card-active={$board?.states[index] && index != 12}
    class:card-free={index == 12}
    onclick={handleClick}
>
    {name}
</button>
