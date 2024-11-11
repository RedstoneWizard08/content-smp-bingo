<script lang="ts">
    import "../app.pcss";
    import { initClient } from "$lib/socket";
    import { page } from "$app/stores";
    import { onMount } from "svelte";
    const { children } = $props();

    onMount(() => {
        initClient($page.url);
    });
</script>

{@render children()}
