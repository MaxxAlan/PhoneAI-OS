import React, { createContext, useContext } from 'react';
import { useAuth as useAuthHook } from '../hooks/useAuth';

// Define the shape of the context value by inferring the return type of our hook
type AuthContextType = ReturnType<typeof useAuthHook>;

// Create the context with an undefined default value
const AuthContext = createContext<AuthContextType | undefined>(undefined);

/**
 * The AuthProvider component wraps the application and makes the authentication state
 * and functions available to all child components.
 */
export const AuthProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
    const auth = useAuthHook();
    return <AuthContext.Provider value={auth}>{children}</AuthContext.Provider>;
};

/**
 * A custom hook to easily consume the AuthContext in any component.
 * It ensures the component is wrapped within an AuthProvider.
 */
export const useAuthContext = () => {
    const context = useContext(AuthContext);
    if (context === undefined) {
        throw new Error('useAuthContext must be used within an AuthProvider');
    }
    return context;
};
