#!/usr/bin/env bash
set -euo pipefail

BRP_URL="http://localhost:15702"
PASS=0
FAIL=0
APP_PID=""

cleanup() {
    if [ -n "$APP_PID" ]; then
        kill "$APP_PID" 2>/dev/null || true
        wait "$APP_PID" 2>/dev/null || true
    fi
}
trap cleanup EXIT

brp_call() {
    local method="$1"
    local params="$2"
    local id="${3:-1}"
    curl -s -X POST "$BRP_URL" \
        -H "Content-Type: application/json" \
        -d "{\"jsonrpc\":\"2.0\",\"id\":$id,\"method\":\"$method\",\"params\":$params}"
}

check() {
    local name="$1"
    local response="$2"
    local pattern="$3"

    if echo "$response" | grep -q "$pattern"; then
        echo "  PASS: $name"
        PASS=$((PASS + 1))
    else
        echo "  FAIL: $name"
        echo "    response: $response"
        FAIL=$((FAIL + 1))
    fi
}

echo "=== Building example_app ==="
cargo build --manifest-path example_app/Cargo.toml 2>&1

echo "=== Launching example_app ==="
cargo run --manifest-path example_app/Cargo.toml &
APP_PID=$!

echo "=== Waiting for BRP endpoint (max 30s) ==="
for i in $(seq 1 30); do
    if curl -sf -o /dev/null "$BRP_URL" 2>/dev/null || \
       brp_call "rpc.discover" "{}" 2>/dev/null | grep -q "result"; then
        echo "  BRP ready after ${i}s"
        break
    fi
    if [ "$i" -eq 30 ]; then
        echo "  FAIL: BRP endpoint not ready after 30s"
        exit 1
    fi
    sleep 1
done

echo ""
echo "=== Running tests ==="

# Test 1: rpc.discover
echo "[1] rpc.discover"
RESP=$(brp_call "rpc.discover" "{}")
check "rpc.discover returns result" "$RESP" '"result"'

# Test 2: world.query with Transform
echo "[2] world.query (Transform)"
RESP=$(brp_call "world.query" '{"data":{"components":["bevy_transform::components::transform::Transform"]}}')
check "world.query returns entities" "$RESP" '"result"'

# Test 3: world.spawn_entity
echo "[3] world.spawn_entity"
RESP=$(brp_call "world.spawn_entity" '{"components":{"bevy_transform::components::transform::Transform":{"translation":[0.0,0.0,0.0],"rotation":[0.0,0.0,0.0,1.0],"scale":[1.0,1.0,1.0]},"bevy_ecs::name::Name":"Test Spawned"}}')
check "world.spawn_entity returns entity" "$RESP" '"result"'

# Extract entity ID from spawn response
ENTITY_ID=$(echo "$RESP" | grep -o '"entity":[0-9]*' | head -1 | cut -d: -f2)
if [ -z "$ENTITY_ID" ]; then
    echo "  FAIL: Could not extract entity ID from spawn response"
    FAIL=$((FAIL + 1))
else
    echo "  Spawned entity ID: $ENTITY_ID"

    # Test 4: world.get_components on spawned entity
    echo "[4] world.get_components"
    RESP=$(brp_call "world.get_components" "{\"entity\":$ENTITY_ID,\"components\":[\"bevy_transform::components::transform::Transform\",\"bevy_ecs::name::Name\"]}")
    check "world.get_components returns data" "$RESP" '"result"'
    check "world.get_components has Name" "$RESP" 'Test Spawned'

    # Test 5: world.insert_components (move entity)
    echo "[5] world.insert_components (set translation.x=99)"
    RESP=$(brp_call "world.insert_components" "{\"entity\":$ENTITY_ID,\"components\":{\"bevy_transform::components::transform::Transform\":{\"translation\":[99.0,0.0,0.0],\"rotation\":[0.0,0.0,0.0,1.0],\"scale\":[1.0,1.0,1.0]}}}")
    check "world.insert_components succeeds" "$RESP" '"result"'

    # Test 6: world.get_components (verify changed)
    echo "[6] world.get_components (verify move)"
    RESP=$(brp_call "world.get_components" "{\"entity\":$ENTITY_ID,\"components\":[\"bevy_transform::components::transform::Transform\"]}")
    check "world.get_components returns data" "$RESP" '"result"'
    check "Transform has x=99" "$RESP" '99'

    # Test 7: world.despawn_entity
    echo "[7] world.despawn_entity"
    RESP=$(brp_call "world.despawn_entity" "{\"entity\":$ENTITY_ID}")
    check "world.despawn_entity succeeds" "$RESP" '"result"'
fi

# Test 8: Apply transform to existing cube
echo "[8] Apply transform to Cube C"
RESP=$(brp_call "world.query" '{"data":{"components":["bevy_ecs::name::Name","bevy_transform::components::transform::Transform"]},"filter":{"with":["bevy_ecs::name::Name"]}}')
CUBE_ID=$(echo "$RESP" | python3 -c "
import sys, json
data = json.load(sys.stdin)
for e in data.get('result', []):
    if e['components'].get('bevy_ecs::name::Name') == 'Cube C':
        print(e['entity'])
        break
" 2>/dev/null)
if [ -z "$CUBE_ID" ]; then
    echo "  FAIL: Could not find Cube C entity"
    FAIL=$((FAIL + 1))
else
    echo "  Cube C entity ID: $CUBE_ID"
    RESP=$(brp_call "world.insert_components" "{\"entity\":$CUBE_ID,\"components\":{\"bevy_transform::components::transform::Transform\":{\"translation\":[0.0,5.0,0.0],\"rotation\":[0.0,0.0,0.383,0.924],\"scale\":[2.0,2.0,2.0]}}}")
    check "insert transform on Cube C succeeds" "$RESP" '"result"'

    RESP=$(brp_call "world.get_components" "{\"entity\":$CUBE_ID,\"components\":[\"bevy_transform::components::transform::Transform\"]}")
    check "Cube C has new translation y=5" "$RESP" '5.0'
    check "Cube C has new scale=2" "$RESP" '2.0'
    check "Cube C has rotation z~0.383" "$RESP" '0.38'
fi

echo ""
echo "=== Results ==="
echo "  Passed: $PASS"
echo "  Failed: $FAIL"
echo ""
if [ "$FAIL" -eq 0 ]; then
    echo "ALL TESTS PASSED"
    exit 0
else
    echo "SOME TESTS FAILED"
    exit 1
fi
