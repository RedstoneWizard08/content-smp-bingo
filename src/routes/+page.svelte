<script lang="ts">
    import { clampString, counts, unique } from "$lib";
    import {
        boards,
        errorStore,
        socketOpen,
        scores,
        user,
        sendSocketData,
        board,
    } from "$lib/socket";
    import { fly } from "svelte/transition";
    import Card from "../components/Card.svelte";
    import CardDisplay from "../components/CardDisplay.svelte";
    import Icon from "@iconify/svelte";
    import { onMount } from "svelte";
    import type { CardData } from "$lib/types";

    let changing = $state(false);
    let submitted = $state(false);
    let username = $state("");
    let error = $state(false);
    let points = $state(0);
    let loading = $state(true);

    let viewing = $state<string | undefined>();
    let viewingBoard: [CardData, boolean][] = $state([]);

    $effect(() => {
        if (!viewing) return;

        if (!Object.keys($boards).includes(viewing) || !Object.keys($scores).includes(viewing))
            return;

        const data: [CardData, boolean][] = [];
        const board = $boards[viewing];
        const state = $scores[viewing];

        for (let i = 0; i < board.length; i++) {
            data.push([board[i], state[0][i]]);
        }

        viewingBoard = data;
    });

    const onSocketOpen = () => {
        if (!$socketOpen) return;

        const fromStorage = localStorage.getItem("username");

        if (fromStorage) {
            if (fromStorage != "") {
                submitted = true;
                sendSocketData({ type: "Login", data: fromStorage });
                username = fromStorage;
                $user = fromStorage;
            } else {
                error = true;
            }
        }

        loading = false;
    };

    onMount(() => {
        if ($socketOpen) onSocketOpen();
        else socketOpen.subscribe(onSocketOpen);
    });

    const handleContinue = () => {
        if (username == "") {
            error = true;
            return;
        }

        error = false;
        submitted = true;
        localStorage.setItem("username", username);

        if (changing) {
            sendSocketData({ type: "ChangeUsername", data: username });
        } else {
            sendSocketData({ type: "Login", data: username });
        }
    };

    const handleLogout = () => {
        localStorage.removeItem("username"), location.reload();
    };

    const handleReset = () => {
        if (!$board) return;

        for (let i = 0; i < $board.cards.length; i++) {
            const card = $board.cards[i];
            const state = $board.states[i];

            if (state) {
                sendSocketData({ type: "Toggle", data: card.id });
            }
        }
    };

    const handleChanging = () => {
        changing = true;
        submitted = false;
        username = $user;
    };

    const handleCancel = () => {
        changing = false;
        submitted = true;
    };

    const viewBoard = (user: string) => {
        return () => {
            viewing = user;
        };
    };

    const allScores = $derived(
        unique(
            Object.values($scores)
                .map((v) => v[1])
                .sort(),
        ),
    );
    const scoreCounts = $derived(
        counts(
            Object.values($scores)
                .map((v) => v[1])
                .sort(),
        ),
    );
</script>

<svelte:head>
    <title>Content SMP Bingo</title>
</svelte:head>

{#if loading || !$socketOpen}
    <div
        in:fly={{ y: 20 }}
        out:fly={{ y: 20 }}
        class="fixed left-0 top-0 z-20 flex h-full w-full flex-col items-center justify-center bg-slate-900 bg-opacity-50"
    >
        <Icon icon="tdesign:load" class="animate-spin" width="5%" />
    </div>
{/if}

{#if !submitted || error}
    <div
        in:fly={{ y: 20 }}
        out:fly={{ y: 20 }}
        class="fixed left-0 top-0 z-10 flex h-full w-full flex-col items-center justify-center bg-slate-900 bg-opacity-50"
    >
        <div
            class="flex h-3/4 w-3/4 flex-col items-center justify-center rounded-lg bg-slate-700 md:h-1/2 md:w-1/2"
        >
            <p class="mb-4 font-ubuntu text-xl">Enter your username</p>
            <input
                type="text"
                bind:value={username}
                placeholder="Username"
                class="form-input rounded-md bg-slate-800 font-ubuntu"
            />

            {#if error}
                <p class="text-red-500">Your username cannot be blank!</p>
            {/if}
            <div class="actions flex flex-row items-center justify-center">
                <button
                    onclick={handleContinue}
                    type="button"
                    class="mt-4 rounded-lg bg-slate-800 p-2 px-4 font-ubuntu transition-all hover:bg-slate-900"
                    >Continue</button
                >
                {#if changing}
                    <button
                        onclick={handleCancel}
                        type="button"
                        class="ml-4 mt-4 rounded-lg bg-red-800 p-2 px-4 font-ubuntu transition-all hover:bg-red-700"
                        >Cancel</button
                    >
                {/if}
            </div>
        </div>
    </div>
{/if}

{#if viewing}
    <div
        in:fly={{ y: 20 }}
        out:fly={{ y: 20 }}
        class="fixed left-0 top-0 z-10 flex h-full w-full flex-col items-center justify-center bg-slate-900 bg-opacity-50"
    >
        <div
            class="flex h-3/4 w-3/4 flex-col items-center justify-start overflow-scroll rounded-lg bg-slate-800 p-4 md:w-[60%]"
        >
            <div class="my-4 flex w-full flex-row items-center justify-between">
                <p class="px-2 font-ubuntu text-xl">{viewing}'s bingo card</p>
                <button
                    class="flex flex-row items-center justify-center rounded-md p-2 hover:bg-slate-900 hover:bg-opacity-60"
                    onclick={() => (viewing = undefined)}><Icon icon="ic:round-close" /></button
                >
            </div>

            <div class="grid w-full grid-cols-5 grid-rows-5 text-xs md:text-base">
                {#each viewingBoard as [card, state], index}
                    <CardDisplay name={card.name} free={index == 12} {state} />
                {/each}
            </div>
        </div>
    </div>
{/if}

{#if $errorStore}
    <div
        class="fixed m-4 flex flex-row items-center justify-between rounded-md bg-red-700 p-4 font-ubuntu"
        in:fly={{ y: 20 }}
        out:fly={{ y: 20 }}
    >
        <p>Error: {$errorStore}</p>
        <button
            type="button"
            class="ml-4 flex flex-row items-center justify-center rounded-md stroke-white p-1 transition-all hover:bg-slate-600 hover:bg-opacity-25"
            aria-label="Close error toast"
            onclick={() => ($errorStore = undefined)}
            ><svg
                width="25px"
                height="25px"
                viewBox="0 0 24 24"
                fill="none"
                xmlns="http://www.w3.org/2000/svg"
                ><g id="Menu / Close_MD"
                    ><path
                        id="Vector"
                        d="M18 18L12 12M12 12L6 6M12 12L18 6M12 12L6 18"
                        stroke-width="2"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                    ></path></g
                ></svg
            ></button
        >
    </div>
{/if}

<div
    class="fixed bottom-0 z-20 flex w-full flex-col items-center justify-between bg-stone-800 p-2 font-ubuntu text-sm md:flex-row"
>
    <p>Website made with love by RedstoneWizard08</p>
    <p>
        Cards contributed by <a href="https://ko-fi.com/doctor4t" class="text-blue-400 underline"
            >Big Rats</a
        >
    </p>
</div>

<div class="flex h-full w-full flex-col lg:grid lg:grid-cols-[75%_25%]">
    <div class="jutsify-center flex flex-col items-center md:pb-14">
        <div class="mb-4 mt-8 flex flex-col items-center justify-center font-ubuntu">
            <p class="text-3xl">Content SMP Bingo</p>

            <p class="text-xl">
                Username: <span class="text-amber-400"
                    >{$user ? clampString($user, 30) : "unset"}</span
                >
                | Points: <span class="text-green-300">{points}</span>
            </p>

            <div class="mt-4 flex flex-row items-center justify-center space-x-4">
                <button
                    type="button"
                    class="rounded-md bg-yellow-800 px-4 py-2 transition-all hover:bg-yellow-600"
                    onclick={handleChanging}>Change username</button
                >

                <button
                    type="button"
                    class="rounded-md bg-cyan-800 px-4 py-2 transition-all hover:bg-cyan-600"
                    onclick={handleLogout}>Sign out</button
                >

                <button
                    type="button"
                    class="rounded-md bg-red-800 px-4 py-2 transition-all hover:bg-red-600"
                    onclick={handleReset}>Reset</button
                >
            </div>
        </div>

        <div class="grid w-full grid-cols-5 grid-rows-5 text-xs md:w-[75%] md:text-base">
            {#each $board?.cards || [] as card, index}
                <Card {...card} {index} />
            {/each}
        </div>
    </div>

    <div
        class="mt-8 flex h-full flex-col items-center justify-start space-y-2 bg-stone-800 p-4 py-8 pb-20 md:overflow-y-scroll lg:fixed lg:left-3/4 lg:mt-0 lg:w-1/4"
    >
        <p class="mb-4 font-ubuntu text-xl">Leaderboard</p>

        <div class="flex w-full flex-row items-center justify-between text-gray-300">
            <p>Username</p>
            <p>Score</p>
        </div>

        {#each Object.entries($scores || {})
            .sort( ([user1, [_data1, _score1]], [user2, [_data2, _score2]]) => (user1 < user2 ? -1 : user1 > user2 ? 1 : 0), )
            .sort(([_user1, [data1, _score1]], [_user2, [data2, _score2]]) => data1.filter(Boolean).length - data2.filter(Boolean).length)
            .sort(([_user1, [_data1, score1]], [_user2, [_data2, score2]]) => score1 - score2)
            .reverse() as [user2, [_data, score]], i}
            <div
                class="flex w-full flex-row items-center justify-between rounded-md bg-slate-700 p-4 font-ubuntu"
            >
                <p class="flex flex-row items-center justify-start text-amber-500">
                    <span class="mr-2 text-amber-300">
                        {#if scoreCounts[score] > 1}
                            (Tie)
                        {/if}
                        #{allScores.length - allScores.indexOf(score)}</span
                    >
                    {clampString(user2, 20)}
                    {#if i == 0 && score > 0}
                        <svg
                            width="25px"
                            height="25px"
                            viewBox="0 0 1024 1024"
                            class="icon ml-2"
                            version="1.1"
                            xmlns="http://www.w3.org/2000/svg"
                            ><path d="M454.5 675.5l-32.4 107.9h181.8L574.5 678" fill="#FBBA22"
                            ></path><path
                                d="M510.1 682.3c215.1 0 215.1-165.2 215.1-165.2V197.4H300.9v319.7s0 165.2 215.1 165.2h-5.9z"
                                fill="#FBBA22"
                            ></path><path
                                d="M515.4 783.4h91.1s89.5 2.3 89.5 80.8H332.4c0-78.6 89.5-80.8 89.5-80.8H513"
                                fill="#C04931"
                            ></path><path
                                d="M816.5 383.8V259.3c0-11.2-9-20.2-20.2-20.2h-50.9v-41.7c0-11.2-9-20.2-20.2-20.2H300.9c-11.2 0-20.2 9-20.2 20.2v41.7h-50.9c-11.2 0-20.2 9-20.2 20.2v124.5c0 1.2-0.7 42.2 27.2 70.9 11.7 12 26.5 19.9 43.9 23.8v38.6c0 1.6 2.1 135.7 147.8 174.7l-21.8 72.7c-39 5.7-94.5 31.2-94.5 99.7 0 11.2 9 20.2 20.2 20.2H696c11.2 0 20.2-9 20.2-20.2 0-69.6-57.2-94.7-96.6-99.9l-20.4-72.9c144.1-39.6 146.2-172.7 146.2-174.3v-38.6c17.4-3.9 32.1-11.8 43.9-23.8 27.9-28.7 27.2-69.7 27.2-70.9z m-550.8 42.7c-16-16.4-15.8-41.9-15.8-42.1V279.6h30.7v156.7c-5.7-2.4-10.8-5.6-14.9-9.8z m338.2 377.1c0.1 0 0.1 0 0 0h2c6.2 0.2 54 3 66.8 40.4h-317c12.8-37.4 60.5-40.2 66.2-40.4h182z m-154.6-40.4l19.1-63.6c12.5 1.6 25.9 2.5 40.1 2.8 0.5 0 1.1 0.1 1.6 0.1h5.9c0.5 0 1.1 0 1.6-0.1 14.9-0.3 28.8-1.3 41.9-3l17.9 63.9H449.3zM705 517c-0.1 5.9-3.5 143.6-191.9 145-17.6-0.1-33.6-1.4-48.1-3.7-1.5-0.9-3-1.7-4.7-2.2-3.2-0.9-6.3-1-9.4-0.4-127.1-27.3-129.7-133.5-129.8-138.6V217.6H705V517z m55.3-90.5c-4.1 4.2-9.1 7.4-15 9.8V279.5H776v104.8c0.1 0.3 0.3 25.8-15.7 42.2z"
                                fill="#211F1E"
                            ></path><path
                                d="M446.7 449.5l-11.2 65.2c-1 5.7 1.4 11.4 6 14.8 4.7 3.4 10.8 3.8 16 1.1l58.5-30.8 58.5 30.8c2.2 1.2 4.6 1.7 7.1 1.7 3.1 0 6.3-1 8.9-2.9 4.7-3.4 7-9.1 6-14.8l-11.2-65.2 47.4-46.2c4.1-4 5.6-10.1 3.8-15.5-1.8-5.5-6.5-9.5-12.2-10.3L559 368l-29.3-59.3c-2.6-5.2-7.8-8.4-13.6-8.4s-11 3.3-13.6 8.4L473.2 368l-65.5 9.5c-5.7 0.8-10.4 4.8-12.2 10.3-1.8 5.5-0.3 11.5 3.8 15.5l47.4 46.2z m38.8-52.6c4.9-0.7 9.2-3.8 11.4-8.3l19.2-38.9 19.2 38.9c2.2 4.5 6.5 7.6 11.4 8.3l43 6.2-31.1 30.3c-3.6 3.5-5.2 8.5-4.4 13.4l7.3 42.8-38.4-20.2c-4.4-2.3-9.7-2.3-14.1 0l-38.4 20.2 7.3-42.8c0.8-4.9-0.8-9.9-4.4-13.4l-31.1-30.3 43.1-6.2z"
                                fill="#211F1E"
                            ></path></svg
                        >
                    {/if}
                </p>
                <div class="flex flex-row items-center justify-end">
                    <button
                        class="flex cursor-pointer flex-row items-center justify-center rounded-md p-2 hover:bg-slate-900 hover:bg-opacity-30"
                        onclick={viewBoard(user2)}><Icon icon="mdi:eye" /></button
                    >
                    <p class="ml-4 text-xl text-green-300">{score}</p>
                </div>
            </div>
        {/each}
    </div>
</div>
